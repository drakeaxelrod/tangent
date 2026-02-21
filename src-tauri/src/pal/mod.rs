pub mod types;
pub mod mock;

use tokio::sync::mpsc;
use types::PeripheralEvent;

/// Trait that all peripheral adapters implement.
pub trait PeripheralAdapter: Send + 'static {
    /// Start the adapter. It sends events through the channel.
    fn start(&mut self, tx: mpsc::UnboundedSender<PeripheralEvent>);
    /// Stop the adapter.
    fn stop(&mut self);
}
