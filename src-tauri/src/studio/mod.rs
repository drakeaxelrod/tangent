pub mod framing;
pub mod rpc;
pub mod transport;

pub mod proto {
    pub mod zmk {
        pub mod studio {
            include!(concat!(env!("OUT_DIR"), "/zmk.studio.rs"));
        }
        pub mod meta {
            include!(concat!(env!("OUT_DIR"), "/zmk.meta.rs"));
        }
        pub mod core {
            include!(concat!(env!("OUT_DIR"), "/zmk.core.rs"));
        }
        pub mod behaviors {
            include!(concat!(env!("OUT_DIR"), "/zmk.behaviors.rs"));
        }
        pub mod keymap {
            include!(concat!(env!("OUT_DIR"), "/zmk.keymap.rs"));
        }
    }
}

// ---------------------------------------------------------------------------
// Serializable payload types for Tauri commands
// ---------------------------------------------------------------------------

use serde::Serialize;

/// Payload returned after a successful connect + handshake.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceSession {
    pub device_name: String,
    pub lock_state: String,
    pub has_physical_layouts: bool,
}

/// Keymap payload returned to the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct KeymapPayload {
    pub layers: Vec<LayerPayload>,
    pub available_layers: u32,
    pub max_layer_name_length: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayerPayload {
    pub id: u32,
    pub name: String,
    pub bindings: Vec<BindingPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BindingPayload {
    pub behavior_id: i32,
    pub param1: u32,
    pub param2: u32,
}

/// Physical layouts payload returned to the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct PhysicalLayoutsPayload {
    pub active_layout_index: u32,
    pub layouts: Vec<LayoutPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutPayload {
    pub name: String,
    pub keys: Vec<KeyAttrsPayload>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyAttrsPayload {
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub rx: i32,
    pub ry: i32,
}

/// A single behavior with its ID and display name.
#[derive(Debug, Clone, Serialize)]
pub struct BehaviorPayload {
    pub id: u32,
    pub display_name: String,
}

// ---------------------------------------------------------------------------
// Conversion helpers: proto types -> serializable payloads
// ---------------------------------------------------------------------------

impl From<proto::zmk::keymap::Keymap> for KeymapPayload {
    fn from(km: proto::zmk::keymap::Keymap) -> Self {
        Self {
            layers: km.layers.into_iter().map(LayerPayload::from).collect(),
            available_layers: km.available_layers,
            max_layer_name_length: km.max_layer_name_length,
        }
    }
}

impl From<proto::zmk::keymap::Layer> for LayerPayload {
    fn from(layer: proto::zmk::keymap::Layer) -> Self {
        Self {
            id: layer.id,
            name: layer.name,
            bindings: layer.bindings.into_iter().map(BindingPayload::from).collect(),
        }
    }
}

impl From<proto::zmk::keymap::BehaviorBinding> for BindingPayload {
    fn from(b: proto::zmk::keymap::BehaviorBinding) -> Self {
        Self {
            behavior_id: b.behavior_id,
            param1: b.param1,
            param2: b.param2,
        }
    }
}

impl From<proto::zmk::keymap::PhysicalLayouts> for PhysicalLayoutsPayload {
    fn from(pl: proto::zmk::keymap::PhysicalLayouts) -> Self {
        Self {
            active_layout_index: pl.active_layout_index,
            layouts: pl.layouts.into_iter().map(LayoutPayload::from).collect(),
        }
    }
}

impl From<proto::zmk::keymap::PhysicalLayout> for LayoutPayload {
    fn from(layout: proto::zmk::keymap::PhysicalLayout) -> Self {
        Self {
            name: layout.name,
            keys: layout.keys.into_iter().map(KeyAttrsPayload::from).collect(),
        }
    }
}

impl From<proto::zmk::keymap::KeyPhysicalAttrs> for KeyAttrsPayload {
    fn from(k: proto::zmk::keymap::KeyPhysicalAttrs) -> Self {
        Self {
            width: k.width,
            height: k.height,
            x: k.x,
            y: k.y,
            r: k.r,
            rx: k.rx,
            ry: k.ry,
        }
    }
}

// ---------------------------------------------------------------------------
// StudioClient — facade combining BleTransport + RpcClient
// ---------------------------------------------------------------------------

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

use self::proto::zmk::core::LockState;
use self::rpc::RpcClient;
use self::transport::{BleTransport, DiscoveredDevice};

/// High-level client for ZMK Studio communication.
///
/// Combines the BLE transport and RPC client behind a single interface.
/// Created lazily on the first scan or connect command.
pub struct StudioClient {
    transport: Arc<tokio::sync::Mutex<BleTransport>>,
    rpc: RpcClient,
    /// The receiving half of the BLE incoming channel.
    /// Consumed once when `start_dispatcher` is called during connect.
    incoming_rx: Option<mpsc::UnboundedReceiver<Vec<u8>>>,
}

impl StudioClient {
    /// Create a new StudioClient.
    ///
    /// Initialises the BLE transport (finds an adapter) and creates the RPC
    /// client. Returns an error if no BLE adapter is available.
    pub async fn new() -> Result<Self, String> {
        let (incoming_tx, incoming_rx) = mpsc::unbounded_channel::<Vec<u8>>();

        let transport = BleTransport::new(incoming_tx)
            .await
            .map_err(|e| e.to_string())?;

        let transport = Arc::new(tokio::sync::Mutex::new(transport));
        let rpc = RpcClient::new(Arc::clone(&transport));

        Ok(Self {
            transport,
            rpc,
            incoming_rx: Some(incoming_rx),
        })
    }

    /// Scan for ZMK Studio BLE devices for the given duration.
    pub async fn scan(&self, duration: Duration) -> Result<Vec<DiscoveredDevice>, String> {
        let transport = self.transport.lock().await;
        transport.scan(duration).await.map_err(|e| e.to_string())
    }

    /// Connect to a device, start the RPC dispatcher, and perform the
    /// handshake sequence (get device info, lock state, physical layouts,
    /// behaviors, and keymap if unlocked).
    pub async fn connect(&mut self, device: &DiscoveredDevice) -> Result<DeviceSession, String> {
        // Connect the BLE transport.
        {
            let mut transport = self.transport.lock().await;
            transport.connect(device).await.map_err(|e| e.to_string())?;
        }

        // Start the RPC dispatcher with the incoming channel.
        if let Some(rx) = self.incoming_rx.take() {
            self.rpc.start_dispatcher(rx).await;
        }

        // --- Handshake sequence ---

        // 1. Get device info.
        let device_info = self
            .rpc
            .get_device_info()
            .await
            .map_err(|e| e.to_string())?;

        let device_name = device_info.name;

        // 2. Get lock state.
        let lock_state = self
            .rpc
            .get_lock_state()
            .await
            .map_err(|e| e.to_string())?;

        let lock_state_str = match lock_state {
            LockState::ZmkStudioCoreLockStateUnlocked => "unlocked".to_string(),
            LockState::ZmkStudioCoreLockStateLocked => "locked".to_string(),
        };

        // 3. Get physical layouts (works regardless of lock state).
        let physical_layouts = self.rpc.get_physical_layouts().await;
        let has_physical_layouts = physical_layouts.is_ok();

        // 4. Get behaviors list (may fail if locked).
        let _ = self.rpc.list_all_behaviors().await;

        // 5. Get keymap if unlocked.
        if lock_state == LockState::ZmkStudioCoreLockStateUnlocked {
            let _ = self.rpc.get_keymap().await;
        }

        Ok(DeviceSession {
            device_name,
            lock_state: lock_state_str,
            has_physical_layouts,
        })
    }

    /// Disconnect from the currently connected device.
    pub async fn disconnect(&self) -> Result<(), String> {
        let mut transport = self.transport.lock().await;
        transport.disconnect().await.map_err(|e| e.to_string())
    }

    /// Get a reference to the underlying RPC client for direct command access.
    pub fn rpc(&self) -> &RpcClient {
        &self.rpc
    }
}
