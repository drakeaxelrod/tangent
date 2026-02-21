// BLE transport layer for ZMK Studio communication.
//
// Connects to a ZMK keyboard over Bluetooth Low Energy using the
// ZMK Studio GATT service. Handles scanning, connecting, reading
// indications, and writing RPC requests.

use btleplug::api::{
    Central, Characteristic, Manager as _, Peripheral as _, ScanFilter, WriteType,
};
use btleplug::platform::{Adapter, Manager, Peripheral};
use futures::StreamExt;
use tokio::sync::mpsc;
use uuid::Uuid;

/// ZMK Studio BLE GATT service UUID.
const ZMK_STUDIO_SERVICE_UUID: Uuid = Uuid::from_u128(0x00000000_0196_6107_c967_c5cfb1c2482a);

/// ZMK Studio RPC characteristic UUID (used for write requests and indications).
const ZMK_STUDIO_RPC_CHAR_UUID: Uuid = Uuid::from_u128(0x00000001_0196_6107_c967_c5cfb1c2482a);

/// A discovered BLE device advertising the ZMK Studio service.
#[derive(Debug, Clone, serde::Serialize)]
pub struct DiscoveredDevice {
    pub name: Option<String>,
    pub address: String,
}

/// Errors that can occur in the BLE transport layer.
#[derive(Debug, thiserror::Error)]
pub enum BleError {
    #[error("no BLE adapter found")]
    NoAdapter,

    #[error("device not found: {0}")]
    DeviceNotFound(String),

    #[error("not connected to a device")]
    NotConnected,

    #[error("RPC characteristic not found on device")]
    CharacteristicNotFound,

    #[error("BLE connection lost")]
    ConnectionLost,

    #[error("btleplug error: {0}")]
    Btleplug(#[from] btleplug::Error),
}

/// BLE transport that connects to a ZMK keyboard via the Studio GATT service.
///
/// Wraps a btleplug adapter and manages the lifecycle of a single peripheral
/// connection. Incoming indication bytes are forwarded to `incoming_tx` for
/// consumption by the framing/RPC layer.
pub struct BleTransport {
    adapter: Adapter,
    peripheral: Option<Peripheral>,
    rpc_characteristic: Option<Characteristic>,
    incoming_tx: mpsc::UnboundedSender<Vec<u8>>,
    reader_task: Option<tokio::task::JoinHandle<()>>,
}

impl BleTransport {
    /// Create a new BLE transport using the first available adapter.
    ///
    /// `incoming_tx` receives raw bytes from BLE indications. These bytes
    /// should be fed into a `FrameDecoder` by the caller.
    pub async fn new(incoming_tx: mpsc::UnboundedSender<Vec<u8>>) -> Result<Self, BleError> {
        let manager = Manager::new().await?;
        let adapters = manager.adapters().await?;
        let adapter = adapters.into_iter().next().ok_or(BleError::NoAdapter)?;

        log::info!("BLE transport initialized with adapter");

        Ok(Self {
            adapter,
            peripheral: None,
            rpc_characteristic: None,
            incoming_tx,
            reader_task: None,
        })
    }

    /// Scan for BLE devices advertising the ZMK Studio service.
    ///
    /// Runs a scan for the given duration and returns all discovered devices
    /// that advertise the ZMK Studio service UUID.
    pub async fn scan(
        &self,
        duration: std::time::Duration,
    ) -> Result<Vec<DiscoveredDevice>, BleError> {
        log::info!("Starting BLE scan for ZMK Studio devices ({:?})", duration);

        self.adapter
            .start_scan(ScanFilter {
                services: vec![ZMK_STUDIO_SERVICE_UUID],
            })
            .await?;

        tokio::time::sleep(duration).await;

        self.adapter.stop_scan().await?;

        let peripherals = self.adapter.peripherals().await?;
        let mut devices = Vec::new();

        for peripheral in peripherals {
            let props = peripheral.properties().await?;
            let Some(props) = props else { continue };

            // Only include devices that advertise the ZMK Studio service.
            if !props
                .services
                .contains(&ZMK_STUDIO_SERVICE_UUID)
            {
                continue;
            }

            let address = props.address.to_string();
            let name = props.local_name.clone();

            log::info!(
                "Discovered ZMK Studio device: name={:?}, address={}",
                name,
                address
            );

            devices.push(DiscoveredDevice { name, address });
        }

        log::info!("BLE scan complete, found {} device(s)", devices.len());
        Ok(devices)
    }

    /// Connect to a discovered device by its address string.
    ///
    /// After connecting, discovers GATT services, locates the RPC
    /// characteristic, subscribes to indications, and spawns a background
    /// task that forwards indication bytes to `incoming_tx`.
    pub async fn connect(&mut self, device: &DiscoveredDevice) -> Result<(), BleError> {
        log::info!("Connecting to device: address={}", device.address);

        // Find the peripheral matching the requested address.
        let peripherals = self.adapter.peripherals().await?;
        let target = {
            let mut found = None;
            for p in peripherals {
                let props = p.properties().await?;
                if let Some(props) = props {
                    if props.address.to_string() == device.address {
                        found = Some(p);
                        break;
                    }
                }
            }
            found
        };

        let peripheral = target.ok_or_else(|| BleError::DeviceNotFound(device.address.clone()))?;

        // Connect to the peripheral.
        peripheral.connect().await?;
        log::info!("Connected to device: {}", device.address);

        // Discover GATT services and characteristics.
        peripheral.discover_services().await?;

        // Find the RPC characteristic.
        let characteristics = peripheral.characteristics();
        let rpc_char = characteristics
            .iter()
            .find(|c| c.uuid == ZMK_STUDIO_RPC_CHAR_UUID)
            .cloned()
            .ok_or(BleError::CharacteristicNotFound)?;

        log::info!("Found ZMK Studio RPC characteristic");

        // Subscribe to indications on the RPC characteristic.
        peripheral.subscribe(&rpc_char).await?;
        log::info!("Subscribed to RPC characteristic indications");

        // Spawn a reader task that forwards indication bytes to the channel.
        let notification_stream = peripheral.notifications().await?;
        let tx = self.incoming_tx.clone();
        let rpc_uuid = rpc_char.uuid;
        let device_address = device.address.clone();

        let reader_handle = tokio::spawn(async move {
            let mut stream = notification_stream;
            while let Some(notification) = stream.next().await {
                if notification.uuid == rpc_uuid {
                    if tx.send(notification.value).is_err() {
                        log::warn!("Incoming channel closed, stopping BLE reader task");
                        break;
                    }
                }
            }
            log::info!(
                "BLE reader task ended for device: {}",
                device_address
            );
        });

        // Abort any previous reader task before storing the new one.
        if let Some(prev_handle) = self.reader_task.take() {
            prev_handle.abort();
        }

        self.peripheral = Some(peripheral);
        self.rpc_characteristic = Some(rpc_char);
        self.reader_task = Some(reader_handle);

        Ok(())
    }

    /// Write framed data to the RPC characteristic.
    ///
    /// Uses `WriteType::WithResponse` to ensure delivery.
    pub async fn write(&self, data: &[u8]) -> Result<(), BleError> {
        let peripheral = self.peripheral.as_ref().ok_or(BleError::NotConnected)?;
        let characteristic = self
            .rpc_characteristic
            .as_ref()
            .ok_or(BleError::NotConnected)?;

        peripheral
            .write(characteristic, data, WriteType::WithResponse)
            .await
            .map_err(|e| {
                log::warn!("BLE write failed: {}", e);
                BleError::Btleplug(e)
            })?;

        Ok(())
    }

    /// Disconnect from the currently connected device.
    ///
    /// Unsubscribes from indications, aborts the reader task, and
    /// disconnects the peripheral.
    pub async fn disconnect(&mut self) -> Result<(), BleError> {
        // Abort the reader task first so it stops processing.
        if let Some(handle) = self.reader_task.take() {
            handle.abort();
            log::info!("BLE reader task aborted");
        }

        if let Some(ref peripheral) = self.peripheral {
            // Unsubscribe from the RPC characteristic if we have it.
            if let Some(ref characteristic) = self.rpc_characteristic {
                if let Err(e) = peripheral.unsubscribe(characteristic).await {
                    log::warn!("Failed to unsubscribe from RPC characteristic: {}", e);
                    // Continue with disconnect even if unsubscribe fails.
                }
            }

            if let Err(e) = peripheral.disconnect().await {
                log::warn!("Failed to disconnect peripheral: {}", e);
                // Still clear our state even if disconnect fails.
            }

            log::info!("Disconnected from BLE device");
        }

        self.peripheral = None;
        self.rpc_characteristic = None;

        Ok(())
    }

    /// Check whether the transport is currently connected to a device.
    pub async fn is_connected(&self) -> bool {
        match &self.peripheral {
            Some(peripheral) => peripheral.is_connected().await.unwrap_or(false),
            None => false,
        }
    }
}

impl Drop for BleTransport {
    fn drop(&mut self) {
        // Abort the reader task on drop to prevent orphaned tasks.
        if let Some(handle) = self.reader_task.take() {
            handle.abort();
        }
    }
}
