use super::{PeripheralAdapter, types::*};
use tokio::sync::mpsc;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

pub struct MockAdapter {
    running: Arc<AtomicBool>,
    tx: Option<mpsc::UnboundedSender<PeripheralEvent>>,
}

impl MockAdapter {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            tx: None,
        }
    }

    /// Send a key event (called from Tauri commands for testing).
    pub fn send_key(&self, half: Half, position: u8, state: KeyState) {
        if let Some(tx) = &self.tx {
            let event = PeripheralEvent::Key(KeyEvent {
                half,
                position,
                state,
                timestamp_ms: 0,
            });
            let _ = tx.send(event);
        }
    }
}

impl PeripheralAdapter for MockAdapter {
    fn start(&mut self, tx: mpsc::UnboundedSender<PeripheralEvent>) {
        self.running.store(true, Ordering::SeqCst);
        self.tx = Some(tx.clone());

        // Send connection events
        let _ = tx.send(PeripheralEvent::Connected { half: Half::Left });
        let _ = tx.send(PeripheralEvent::Connected { half: Half::Right });
        let _ = tx.send(PeripheralEvent::BatteryLevel { half: Half::Left, percent: 85 });
        let _ = tx.send(PeripheralEvent::BatteryLevel { half: Half::Right, percent: 72 });

        log::info!("Mock adapter started — both halves connected");
    }

    fn stop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(tx) = &self.tx {
            let _ = tx.send(PeripheralEvent::Disconnected { half: Half::Left });
            let _ = tx.send(PeripheralEvent::Disconnected { half: Half::Right });
        }
        self.tx = None;
        log::info!("Mock adapter stopped");
    }
}
