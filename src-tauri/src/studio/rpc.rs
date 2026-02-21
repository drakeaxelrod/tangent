// RPC client for ZMK Studio communication.
//
// Sits above the framing layer: encodes protobuf Request messages into
// framed bytes, writes them to BleTransport, and routes incoming
// Response/Notification messages back to callers via oneshot channels
// and a broadcast notification channel.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use prost::Message;
use tokio::sync::{broadcast, mpsc, oneshot, Mutex};

use super::framing::{encode_frame, FrameDecoder};
use super::transport::BleTransport;

// Re-export proto types used in the public API.
use super::proto::zmk::behaviors::{
    self as zmk_behaviors, GetBehaviorDetailsResponse, ListAllBehaviorsResponse,
};
use super::proto::zmk::core::{self as zmk_core, GetDeviceInfoResponse, LockState};
use super::proto::zmk::keymap::{
    self as zmk_keymap, BehaviorBinding, Keymap, PhysicalLayouts, SetLayerBindingRequest,
};
use super::proto::zmk::meta;
use super::proto::zmk::studio::{
    request, request_response, response, Notification, Request, RequestResponse, Response,
};

/// Default timeout for RPC requests.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

/// Capacity of the notification broadcast channel.
const NOTIFICATION_CHANNEL_CAPACITY: usize = 64;

/// Errors that can occur during RPC operations.
#[derive(Debug, thiserror::Error)]
pub enum RpcError {
    #[error("transport error: {0}")]
    Transport(#[from] super::transport::BleError),

    #[error("failed to encode protobuf message: {0}")]
    Encode(#[from] prost::EncodeError),

    #[error("failed to decode protobuf message: {0}")]
    Decode(#[from] prost::DecodeError),

    #[error("request timed out after {0:?}")]
    Timeout(Duration),

    #[error("device returned error: {0}")]
    DeviceError(String),

    #[error("device requires unlock before this operation")]
    UnlockRequired,

    #[error("unexpected response type for request")]
    UnexpectedResponse,
}

/// RPC client that communicates with a ZMK keyboard via the Studio protocol.
///
/// Manages request/response correlation via auto-incrementing IDs, routes
/// incoming responses to pending callers, and forwards notifications to
/// a broadcast channel.
pub struct RpcClient {
    transport: Arc<Mutex<BleTransport>>,
    next_request_id: AtomicU32,
    pending: Arc<Mutex<HashMap<u32, oneshot::Sender<RequestResponse>>>>,
    notification_tx: broadcast::Sender<Notification>,
    dispatcher_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl RpcClient {
    /// Create a new RPC client wrapping the given BLE transport.
    ///
    /// The caller must also call `start_dispatcher` with the `incoming_rx`
    /// channel from the transport to begin processing incoming data.
    pub fn new(transport: Arc<Mutex<BleTransport>>) -> Self {
        let (notification_tx, _) = broadcast::channel(NOTIFICATION_CHANNEL_CAPACITY);

        Self {
            transport,
            next_request_id: AtomicU32::new(1),
            pending: Arc::new(Mutex::new(HashMap::new())),
            notification_tx,
            dispatcher_handle: Mutex::new(None),
        }
    }

    /// Subscribe to device notifications (lock state changes, unsaved changes, etc.).
    pub fn subscribe_notifications(&self) -> broadcast::Receiver<Notification> {
        self.notification_tx.subscribe()
    }

    /// Start the dispatcher task that processes incoming BLE data.
    ///
    /// Reads raw byte chunks from `incoming_rx`, reassembles frames via
    /// `FrameDecoder`, decodes protobuf `Response` messages, and routes
    /// them to pending request callers or the notification channel.
    pub async fn start_dispatcher(&self, mut incoming_rx: mpsc::UnboundedReceiver<Vec<u8>>) {
        let pending = Arc::clone(&self.pending);
        let notification_tx = self.notification_tx.clone();

        let handle = tokio::spawn(async move {
            let mut decoder = FrameDecoder::new();

            while let Some(chunk) = incoming_rx.recv().await {
                let frames = decoder.feed(&chunk);

                for frame_bytes in frames {
                    let response = match Response::decode(frame_bytes.as_slice()) {
                        Ok(r) => r,
                        Err(e) => {
                            log::warn!("Failed to decode protobuf Response: {}", e);
                            continue;
                        }
                    };

                    match response.r#type {
                        Some(response::Type::RequestResponse(req_resp)) => {
                            let request_id = req_resp.request_id;
                            let mut map = pending.lock().await;
                            if let Some(sender) = map.remove(&request_id) {
                                if sender.send(req_resp).is_err() {
                                    log::warn!(
                                        "Pending receiver dropped for request_id={}",
                                        request_id
                                    );
                                }
                            } else {
                                log::warn!(
                                    "No pending request for request_id={}, discarding",
                                    request_id
                                );
                            }
                        }
                        Some(response::Type::Notification(notification)) => {
                            // Broadcast to all subscribers; ignore send errors
                            // (no active subscribers is not an error).
                            let _ = notification_tx.send(notification);
                        }
                        None => {
                            log::warn!("Received Response with no type set, discarding");
                        }
                    }
                }
            }

            log::info!("RPC dispatcher: incoming channel closed, shutting down");
        });

        let mut guard = self.dispatcher_handle.lock().await;
        if let Some(prev) = guard.take() {
            prev.abort();
        }
        *guard = Some(handle);
    }

    /// Send an RPC request and await the response with a timeout.
    ///
    /// Assigns an auto-incrementing request ID, encodes the protobuf
    /// `Request`, frames it, writes to the BLE transport, and waits
    /// for the matching `RequestResponse`.
    pub async fn request(
        &self,
        subsystem: request::Subsystem,
        timeout: Duration,
    ) -> Result<RequestResponse, RpcError> {
        let request_id = self.next_request_id.fetch_add(1, Ordering::Relaxed);

        let request = Request {
            request_id,
            subsystem: Some(subsystem),
        };

        // Encode to protobuf bytes.
        let mut buf = Vec::new();
        request.encode(&mut buf)?;

        // Frame the encoded bytes.
        let frame = encode_frame(&buf);

        // Register the oneshot channel before writing, so we cannot miss
        // a fast response.
        let (tx, rx) = oneshot::channel();
        {
            let mut map = self.pending.lock().await;
            map.insert(request_id, tx);
        }

        // Write to transport.
        let write_result = {
            let transport = self.transport.lock().await;
            transport.write(&frame).await
        };

        if let Err(e) = write_result {
            // Clean up the pending entry on write failure.
            let mut map = self.pending.lock().await;
            map.remove(&request_id);
            return Err(RpcError::Transport(e));
        }

        // Await the response with timeout.
        match tokio::time::timeout(timeout, rx).await {
            Ok(Ok(response)) => {
                // Check for meta error responses (e.g. UNLOCK_REQUIRED).
                Self::check_meta_error(&response)?;
                Ok(response)
            }
            Ok(Err(_)) => {
                // Oneshot sender was dropped (dispatcher shut down).
                Err(RpcError::UnexpectedResponse)
            }
            Err(_) => {
                // Timeout: clean up the pending entry.
                let mut map = self.pending.lock().await;
                map.remove(&request_id);
                Err(RpcError::Timeout(timeout))
            }
        }
    }

    /// Check if a `RequestResponse` contains a meta-level error.
    fn check_meta_error(response: &RequestResponse) -> Result<(), RpcError> {
        if let Some(request_response::Subsystem::Meta(ref meta_resp)) = response.subsystem {
            if let Some(ref response_type) = meta_resp.response_type {
                match response_type {
                    meta::response::ResponseType::SimpleError(code) => {
                        let error = meta::ErrorConditions::try_from(*code);
                        match error {
                            Ok(meta::ErrorConditions::UnlockRequired) => {
                                return Err(RpcError::UnlockRequired);
                            }
                            Ok(condition) => {
                                return Err(RpcError::DeviceError(
                                    condition.as_str_name().to_string(),
                                ));
                            }
                            Err(_) => {
                                return Err(RpcError::DeviceError(format!(
                                    "unknown error code: {}",
                                    code
                                )));
                            }
                        }
                    }
                    meta::response::ResponseType::NoResponse(_) => {
                        // No-op response; not an error but nothing useful either.
                        return Err(RpcError::UnexpectedResponse);
                    }
                }
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // Convenience methods
    // -----------------------------------------------------------------

    /// Get device information (name, serial number).
    pub async fn get_device_info(&self) -> Result<GetDeviceInfoResponse, RpcError> {
        let subsystem = request::Subsystem::Core(zmk_core::Request {
            request_type: Some(zmk_core::request::RequestType::GetDeviceInfo(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Core(core_resp)) => match core_resp.response_type {
                Some(zmk_core::response::ResponseType::GetDeviceInfo(info)) => Ok(info),
                _ => Err(RpcError::UnexpectedResponse),
            },
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Get the current lock state of the device.
    pub async fn get_lock_state(&self) -> Result<LockState, RpcError> {
        let subsystem = request::Subsystem::Core(zmk_core::Request {
            request_type: Some(zmk_core::request::RequestType::GetLockState(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Core(core_resp)) => match core_resp.response_type {
                Some(zmk_core::response::ResponseType::GetLockState(state_i32)) => {
                    LockState::try_from(state_i32).map_err(|_| {
                        RpcError::DeviceError(format!("unknown lock state: {}", state_i32))
                    })
                }
                _ => Err(RpcError::UnexpectedResponse),
            },
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Get the full keymap from the device.
    pub async fn get_keymap(&self) -> Result<Keymap, RpcError> {
        let subsystem = request::Subsystem::Keymap(zmk_keymap::Request {
            request_type: Some(zmk_keymap::request::RequestType::GetKeymap(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Keymap(keymap_resp)) => {
                match keymap_resp.response_type {
                    Some(zmk_keymap::response::ResponseType::GetKeymap(keymap)) => Ok(keymap),
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Get the physical layouts supported by the device.
    pub async fn get_physical_layouts(&self) -> Result<PhysicalLayouts, RpcError> {
        let subsystem = request::Subsystem::Keymap(zmk_keymap::Request {
            request_type: Some(zmk_keymap::request::RequestType::GetPhysicalLayouts(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Keymap(keymap_resp)) => {
                match keymap_resp.response_type {
                    Some(zmk_keymap::response::ResponseType::GetPhysicalLayouts(layouts)) => {
                        Ok(layouts)
                    }
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// List all behavior IDs supported by the device.
    pub async fn list_all_behaviors(&self) -> Result<ListAllBehaviorsResponse, RpcError> {
        let subsystem = request::Subsystem::Behaviors(zmk_behaviors::Request {
            request_type: Some(zmk_behaviors::request::RequestType::ListAllBehaviors(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Behaviors(beh_resp)) => {
                match beh_resp.response_type {
                    Some(zmk_behaviors::response::ResponseType::ListAllBehaviors(list)) => {
                        Ok(list)
                    }
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Get detailed information about a specific behavior.
    pub async fn get_behavior_details(
        &self,
        behavior_id: u32,
    ) -> Result<GetBehaviorDetailsResponse, RpcError> {
        let subsystem = request::Subsystem::Behaviors(zmk_behaviors::Request {
            request_type: Some(zmk_behaviors::request::RequestType::GetBehaviorDetails(
                zmk_behaviors::GetBehaviorDetailsRequest { behavior_id },
            )),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Behaviors(beh_resp)) => {
                match beh_resp.response_type {
                    Some(zmk_behaviors::response::ResponseType::GetBehaviorDetails(details)) => {
                        Ok(details)
                    }
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Set a key binding on a specific layer and key position.
    pub async fn set_layer_binding(
        &self,
        layer_id: u32,
        key_position: i32,
        behavior_id: i32,
        param1: u32,
        param2: u32,
    ) -> Result<zmk_keymap::SetLayerBindingResponse, RpcError> {
        let subsystem = request::Subsystem::Keymap(zmk_keymap::Request {
            request_type: Some(zmk_keymap::request::RequestType::SetLayerBinding(
                SetLayerBindingRequest {
                    layer_id,
                    key_position,
                    binding: Some(BehaviorBinding {
                        behavior_id,
                        param1,
                        param2,
                    }),
                },
            )),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Keymap(keymap_resp)) => {
                match keymap_resp.response_type {
                    Some(zmk_keymap::response::ResponseType::SetLayerBinding(code)) => {
                        zmk_keymap::SetLayerBindingResponse::try_from(code).map_err(|_| {
                            RpcError::DeviceError(format!(
                                "unknown SetLayerBindingResponse code: {}",
                                code
                            ))
                        })
                    }
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Save pending changes to the device's persistent storage.
    pub async fn save_changes(&self) -> Result<(), RpcError> {
        let subsystem = request::Subsystem::Keymap(zmk_keymap::Request {
            request_type: Some(zmk_keymap::request::RequestType::SaveChanges(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Keymap(keymap_resp)) => {
                match keymap_resp.response_type {
                    Some(zmk_keymap::response::ResponseType::SaveChanges(save_resp)) => {
                        match save_resp.result {
                            Some(zmk_keymap::save_changes_response::Result::Ok(_)) => Ok(()),
                            Some(zmk_keymap::save_changes_response::Result::Err(code)) => {
                                let err = zmk_keymap::SaveChangesErrorCode::try_from(code)
                                    .map(|c| c.as_str_name().to_string())
                                    .unwrap_or_else(|_| format!("unknown error code: {}", code));
                                Err(RpcError::DeviceError(err))
                            }
                            None => Err(RpcError::UnexpectedResponse),
                        }
                    }
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }

    /// Discard pending unsaved changes on the device.
    pub async fn discard_changes(&self) -> Result<(), RpcError> {
        let subsystem = request::Subsystem::Keymap(zmk_keymap::Request {
            request_type: Some(zmk_keymap::request::RequestType::DiscardChanges(true)),
        });

        let resp = self.request(subsystem, DEFAULT_TIMEOUT).await?;

        match resp.subsystem {
            Some(request_response::Subsystem::Keymap(keymap_resp)) => {
                match keymap_resp.response_type {
                    Some(zmk_keymap::response::ResponseType::DiscardChanges(_)) => Ok(()),
                    _ => Err(RpcError::UnexpectedResponse),
                }
            }
            _ => Err(RpcError::UnexpectedResponse),
        }
    }
}

impl Drop for RpcClient {
    fn drop(&mut self) {
        // Abort the dispatcher task on drop to prevent orphaned tasks.
        // We use try_lock since Drop is synchronous.
        if let Ok(mut guard) = self.dispatcher_handle.try_lock() {
            if let Some(handle) = guard.take() {
                handle.abort();
            }
        }
    }
}
