use super::{PeripheralAdapter, types::PeripheralEvent};
use tokio::sync::mpsc;

pub struct MockAdapter;

impl MockAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl PeripheralAdapter for MockAdapter {
    fn start(&mut self, _tx: mpsc::UnboundedSender<PeripheralEvent>) {
        // Will be implemented in Task 7
    }

    fn stop(&mut self) {}
}
