#[cfg(target_os = "linux")]
pub mod linux;

/// Trait for HID output backends.
pub trait HidOutput: Send {
    fn write_report(&mut self, report: &super::engine::hid_report::HidReport) -> Result<(), Box<dyn std::error::Error>>;
}

#[cfg(target_os = "linux")]
impl HidOutput for linux::UinputOutput {
    fn write_report(&mut self, report: &super::engine::hid_report::HidReport) -> Result<(), Box<dyn std::error::Error>> {
        self.write_report(report)
    }
}
