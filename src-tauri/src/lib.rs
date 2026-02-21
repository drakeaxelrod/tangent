mod pal;
mod engine;
mod hid;
mod studio;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

use tauri::Emitter;

use pal::types::*;
use pal::mock::MockAdapter;
use pal::PeripheralAdapter;

use studio::{
    BehaviorPayload, DeviceSession, KeymapPayload, PhysicalLayoutsPayload, StudioClient,
};
use studio::transport::DiscoveredDevice;

struct AppState {
    mock_adapter: Mutex<MockAdapter>,
    event_tx: mpsc::UnboundedSender<PeripheralEvent>,
    studio: Arc<tokio::sync::Mutex<Option<StudioClient>>>,
}

// ---------------------------------------------------------------------------
// Helper: ensure StudioClient is initialised (lazy init)
// ---------------------------------------------------------------------------

/// Ensure the StudioClient is initialised inside the mutex, creating it if
/// needed. Returns an error string if BLE is not available.
async fn ensure_studio(
    studio_lock: &tokio::sync::Mutex<Option<StudioClient>>,
) -> Result<(), String> {
    let mut guard = studio_lock.lock().await;
    if guard.is_none() {
        let client = StudioClient::new().await?;
        *guard = Some(client);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Mock adapter commands (pre-existing)
// ---------------------------------------------------------------------------

#[tauri::command]
fn start_mock(state: tauri::State<'_, AppState>) -> String {
    let mut adapter = state.mock_adapter.lock().unwrap();
    adapter.start(state.event_tx.clone());
    "Mock adapter started".into()
}

#[tauri::command]
fn stop_mock(state: tauri::State<'_, AppState>) -> String {
    let mut adapter = state.mock_adapter.lock().unwrap();
    adapter.stop();
    "Mock adapter stopped".into()
}

#[tauri::command]
fn send_mock_key(state: tauri::State<'_, AppState>, half: String, position: u8, pressed: bool) -> String {
    let h = if half == "left" { Half::Left } else { Half::Right };
    let s = if pressed { KeyState::Pressed } else { KeyState::Released };
    let adapter = state.mock_adapter.lock().unwrap();
    adapter.send_key(h, position, s);
    format!("Sent {:?} {} at position {}", s, half, position)
}

// ---------------------------------------------------------------------------
// Studio commands
// ---------------------------------------------------------------------------

/// Scan for ZMK Studio BLE devices (5 second scan).
#[tauri::command]
async fn studio_scan(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<DiscoveredDevice>, String> {
    let studio_arc = Arc::clone(&state.studio);
    ensure_studio(&studio_arc).await?;

    let guard = studio_arc.lock().await;
    let client = guard.as_ref().unwrap();
    client.scan(Duration::from_secs(5)).await
}

/// Connect to a ZMK Studio device by address and perform the handshake.
#[tauri::command]
async fn studio_connect(
    state: tauri::State<'_, AppState>,
    address: String,
) -> Result<DeviceSession, String> {
    let studio_arc = Arc::clone(&state.studio);
    ensure_studio(&studio_arc).await?;

    let mut guard = studio_arc.lock().await;
    let client = guard.as_mut().unwrap();

    let device = DiscoveredDevice {
        name: None,
        address,
    };
    client.connect(&device).await
}

/// Disconnect from the currently connected ZMK Studio device.
#[tauri::command]
async fn studio_disconnect(
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    match guard.as_ref() {
        Some(client) => client.disconnect().await,
        None => Err("Studio client not initialised".to_string()),
    }
}

/// Fetch the current keymap from the connected device.
#[tauri::command]
async fn studio_get_keymap(
    state: tauri::State<'_, AppState>,
) -> Result<KeymapPayload, String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    let keymap = client
        .rpc()
        .get_keymap()
        .await
        .map_err(|e| e.to_string())?;

    Ok(KeymapPayload::from(keymap))
}

/// Set a key binding on a specific layer and position.
#[tauri::command]
async fn studio_set_layer_binding(
    state: tauri::State<'_, AppState>,
    layer_id: u32,
    key_position: i32,
    behavior_id: i32,
    param1: u32,
    param2: u32,
) -> Result<String, String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    let resp = client
        .rpc()
        .set_layer_binding(layer_id, key_position, behavior_id, param1, param2)
        .await
        .map_err(|e| e.to_string())?;

    Ok(resp.as_str_name().to_string())
}

/// Save pending changes to the device's persistent storage.
#[tauri::command]
async fn studio_save_changes(
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    client
        .rpc()
        .save_changes()
        .await
        .map_err(|e| e.to_string())
}

/// Discard pending unsaved changes on the device.
#[tauri::command]
async fn studio_discard_changes(
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    client
        .rpc()
        .discard_changes()
        .await
        .map_err(|e| e.to_string())
}

/// Get the physical layouts supported by the connected device.
#[tauri::command]
async fn studio_get_physical_layouts(
    state: tauri::State<'_, AppState>,
) -> Result<PhysicalLayoutsPayload, String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    let layouts = client
        .rpc()
        .get_physical_layouts()
        .await
        .map_err(|e| e.to_string())?;

    Ok(PhysicalLayoutsPayload::from(layouts))
}

/// List all behaviors supported by the connected device, with details.
#[tauri::command]
async fn studio_list_behaviors(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<BehaviorPayload>, String> {
    let studio_arc = Arc::clone(&state.studio);
    let guard = studio_arc.lock().await;
    let client = guard.as_ref().ok_or("Studio client not initialised")?;

    let list_resp = client
        .rpc()
        .list_all_behaviors()
        .await
        .map_err(|e| e.to_string())?;

    let mut behaviors = Vec::new();
    for behavior_id in list_resp.behaviors {
        match client.rpc().get_behavior_details(behavior_id).await {
            Ok(details) => {
                behaviors.push(BehaviorPayload {
                    id: details.id,
                    display_name: details.display_name,
                });
            }
            Err(e) => {
                log::warn!(
                    "Failed to get details for behavior {}: {}",
                    behavior_id,
                    e
                );
            }
        }
    }

    Ok(behaviors)
}

// ---------------------------------------------------------------------------
// Notification forwarder
// ---------------------------------------------------------------------------

use studio::proto::zmk::studio::notification::Subsystem as NotifSubsystem;
use studio::proto::zmk::core::notification::NotificationType as CoreNotifType;
use studio::proto::zmk::keymap::notification::NotificationType as KeymapNotifType;

/// Spawn a background task that forwards ZMK Studio notifications as Tauri events.
fn spawn_notification_forwarder(
    app_handle: tauri::AppHandle,
    studio_arc: Arc<tokio::sync::Mutex<Option<StudioClient>>>,
) {
    tauri::async_runtime::spawn(async move {
        // Wait until the studio client is initialised so we can subscribe.
        // We poll periodically rather than blocking setup.
        let mut rx = loop {
            {
                let guard = studio_arc.lock().await;
                if let Some(ref client) = *guard {
                    break client.rpc().subscribe_notifications();
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        };

        loop {
            match rx.recv().await {
                Ok(notification) => {
                    if let Some(subsystem) = notification.subsystem {
                        match subsystem {
                            NotifSubsystem::Core(core_notif) => {
                                if let Some(notif_type) = core_notif.notification_type {
                                    match notif_type {
                                        CoreNotifType::LockStateChanged(state_i32) => {
                                            let state_str =
                                                if state_i32 == studio::proto::zmk::core::LockState::ZmkStudioCoreLockStateUnlocked as i32 {
                                                    "unlocked"
                                                } else {
                                                    "locked"
                                                };
                                            let _ = app_handle
                                                .emit("studio:lock-state-changed", state_str);
                                            log::info!(
                                                "Emitted studio:lock-state-changed = {}",
                                                state_str
                                            );
                                        }
                                    }
                                }
                            }
                            NotifSubsystem::Keymap(keymap_notif) => {
                                if let Some(notif_type) = keymap_notif.notification_type {
                                    match notif_type {
                                        KeymapNotifType::UnsavedChangesStatusChanged(
                                            has_unsaved,
                                        ) => {
                                            let _ = app_handle.emit(
                                                "studio:unsaved-changes",
                                                has_unsaved,
                                            );
                                            log::info!(
                                                "Emitted studio:unsaved-changes = {}",
                                                has_unsaved
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    log::warn!("Notification forwarder lagged, missed {} messages", n);
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    log::info!("Notification channel closed, stopping forwarder");
                    break;
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// App entry point
// ---------------------------------------------------------------------------

pub fn run() {
    env_logger::init();

    let (tx, rx) = mpsc::unbounded_channel::<PeripheralEvent>();

    let studio_arc = Arc::new(tokio::sync::Mutex::new(None::<StudioClient>));

    tauri::Builder::default()
        .manage(AppState {
            mock_adapter: Mutex::new(MockAdapter::new()),
            event_tx: tx,
            studio: Arc::clone(&studio_arc),
        })
        .invoke_handler(tauri::generate_handler![
            start_mock,
            stop_mock,
            send_mock_key,
            studio_scan,
            studio_connect,
            studio_disconnect,
            studio_get_keymap,
            studio_set_layer_binding,
            studio_save_changes,
            studio_discard_changes,
            studio_get_physical_layouts,
            studio_list_behaviors,
        ])
        .setup(move |app| {
            let app_handle = app.handle().clone();
            // HID disabled by default in dev (needs root for uinput)
            let hid_enabled = std::env::var("TANGENT_HID").unwrap_or_default() == "1";

            tauri::async_runtime::spawn(async move {
                engine::processor::run_engine_loop(app_handle, rx, hid_enabled).await;
            });

            // Spawn the notification forwarder for ZMK Studio events.
            let app_handle_studio = app.handle().clone();
            spawn_notification_forwarder(app_handle_studio, studio_arc);

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
