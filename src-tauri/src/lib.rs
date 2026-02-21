mod pal;
mod engine;
mod hid;
mod studio;

use std::sync::Mutex;
use tokio::sync::mpsc;

use pal::types::*;
use pal::mock::MockAdapter;
use pal::PeripheralAdapter;

struct AppState {
    mock_adapter: Mutex<MockAdapter>,
    event_tx: mpsc::UnboundedSender<PeripheralEvent>,
}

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

pub fn run() {
    env_logger::init();

    let (tx, rx) = mpsc::unbounded_channel::<PeripheralEvent>();

    tauri::Builder::default()
        .manage(AppState {
            mock_adapter: Mutex::new(MockAdapter::new()),
            event_tx: tx,
        })
        .invoke_handler(tauri::generate_handler![
            start_mock,
            stop_mock,
            send_mock_key,
        ])
        .setup(|app| {
            let app_handle = app.handle().clone();
            // HID disabled by default in dev (needs root for uinput)
            let hid_enabled = std::env::var("TANGENT_HID").unwrap_or_default() == "1";

            tauri::async_runtime::spawn(async move {
                engine::processor::run_engine_loop(app_handle, rx, hid_enabled).await;
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
