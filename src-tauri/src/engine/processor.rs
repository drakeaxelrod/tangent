use tokio::sync::mpsc;
use tauri::{AppHandle, Emitter};
use serde::Serialize;

use crate::pal::types::*;
use super::keymap::{KeymapEngine, Layer, Binding, EngineOutput};
use super::keycodes::KeyCode;
use super::hid_report::HidReportBuilder;

#[derive(Clone, Serialize)]
struct KeyEventPayload {
    half: String,
    position: u8,
    state: String,
    timestamp: u32,
}

#[derive(Clone, Serialize)]
struct ConnectionPayload {
    status: String,
}

/// Creates a default 6-key demo keymap for testing.
pub fn demo_keymap() -> KeymapEngine {
    let base = Layer {
        name: "Base".into(),
        bindings: vec![
            Binding::KeyPress(KeyCode::Q),
            Binding::KeyPress(KeyCode::W),
            Binding::KeyPress(KeyCode::E),
            Binding::KeyPress(KeyCode::R),
            Binding::KeyPress(KeyCode::T),
            Binding::MomentaryLayer(1),
            // Right half
            Binding::KeyPress(KeyCode::Y),
            Binding::KeyPress(KeyCode::U),
            Binding::KeyPress(KeyCode::I),
            Binding::KeyPress(KeyCode::O),
            Binding::KeyPress(KeyCode::P),
            Binding::KeyPress(KeyCode::Backspace),
        ],
    };
    let lower = Layer {
        name: "Lower".into(),
        bindings: vec![
            Binding::KeyPress(KeyCode::Num1),
            Binding::KeyPress(KeyCode::Num2),
            Binding::KeyPress(KeyCode::Num3),
            Binding::KeyPress(KeyCode::Num4),
            Binding::KeyPress(KeyCode::Num5),
            Binding::Transparent,
            Binding::KeyPress(KeyCode::Num6),
            Binding::KeyPress(KeyCode::Num7),
            Binding::KeyPress(KeyCode::Num8),
            Binding::KeyPress(KeyCode::Num9),
            Binding::KeyPress(KeyCode::Num0),
            Binding::KeyPress(KeyCode::Backspace),
        ],
    };
    KeymapEngine::new(vec![base, lower], 12)
}

/// Resolve unified position from half + position.
fn resolve_position(half: Half, position: u8, keys_per_half: u8) -> usize {
    match half {
        Half::Left => position as usize,
        Half::Right => (keys_per_half + position) as usize,
    }
}

/// Run the engine event loop. Reads from the PAL channel, processes through
/// the keymap engine and HID report builder, and emits Tauri events.
pub async fn run_engine_loop(
    app: AppHandle,
    mut rx: mpsc::UnboundedReceiver<PeripheralEvent>,
    hid_enabled: bool,
) {
    let mut engine = demo_keymap();
    let mut hid_builder = HidReportBuilder::new();
    let keys_per_half: u8 = 6;

    #[cfg(target_os = "linux")]
    let mut hid_output = if hid_enabled {
        match crate::hid::linux::UinputOutput::new() {
            Ok(output) => {
                log::info!("HID output enabled (uinput)");
                Some(output)
            }
            Err(e) => {
                log::warn!("Failed to create uinput device: {}. HID output disabled.", e);
                None
            }
        }
    } else {
        None
    };

    #[cfg(not(target_os = "linux"))]
    let mut hid_output: Option<()> = None;

    log::info!("Engine loop started");

    while let Some(event) = rx.recv().await {
        match event {
            PeripheralEvent::Key(key_event) => {
                let position = resolve_position(key_event.half, key_event.position, keys_per_half);

                let outputs = match key_event.state {
                    KeyState::Pressed => engine.process_press(position),
                    KeyState::Released => engine.process_release(position),
                };

                if !outputs.is_empty() {
                    let report = hid_builder.apply(&outputs);

                    #[cfg(target_os = "linux")]
                    if let Some(ref mut output) = hid_output {
                        if let Err(e) = output.write_report(&report) {
                            log::error!("HID write error: {}", e);
                        }
                    }

                    let _ = hid_output; // Suppress unused warning on non-Linux
                }

                // Emit to frontend
                let _ = app.emit("key-event", KeyEventPayload {
                    half: format!("{:?}", key_event.half).to_lowercase(),
                    position: key_event.position,
                    state: format!("{:?}", key_event.state).to_lowercase(),
                    timestamp: key_event.timestamp_ms,
                });

                let _ = app.emit("active-layer", engine.active_layer_name().to_string());
            }
            PeripheralEvent::Connected { half } => {
                log::info!("{:?} half connected", half);
                let _ = app.emit("connection-status", "connected");
            }
            PeripheralEvent::Disconnected { half } => {
                log::info!("{:?} half disconnected", half);
                let _ = app.emit("connection-status", "disconnected");
            }
            PeripheralEvent::BatteryLevel { half, percent } => {
                log::info!("{:?} battery: {}%", half, percent);
            }
        }
    }

    log::info!("Engine loop stopped");
}
