use super::keycodes::{KeyCode, Modifier};
use super::keymap::EngineOutput;

/// Standard 6KRO HID keyboard report.
#[derive(Debug, Clone, PartialEq)]
pub struct HidReport {
    pub modifiers: u8,
    pub keycodes: [u8; 6],
}

impl HidReport {
    pub fn empty() -> Self {
        Self { modifiers: 0, keycodes: [0; 6] }
    }
}

/// Tracks pressed keys and builds HID reports.
pub struct HidReportBuilder {
    pressed_keys: Vec<KeyCode>,
    pressed_modifiers: u8,
}

impl HidReportBuilder {
    pub fn new() -> Self {
        Self { pressed_keys: Vec::new(), pressed_modifiers: 0 }
    }

    pub fn apply(&mut self, outputs: &[EngineOutput]) -> HidReport {
        for output in outputs {
            match output {
                EngineOutput::KeyDown(kc) => {
                    if !self.pressed_keys.contains(kc) { self.pressed_keys.push(*kc); }
                }
                EngineOutput::KeyUp(kc) => { self.pressed_keys.retain(|k| k != kc); }
                EngineOutput::ModifierDown(m) => { self.pressed_modifiers |= *m as u8; }
                EngineOutput::ModifierUp(m) => { self.pressed_modifiers &= !(*m as u8); }
            }
        }
        self.build_report()
    }

    fn build_report(&self) -> HidReport {
        let mut report = HidReport { modifiers: self.pressed_modifiers, keycodes: [0; 6] };
        for (i, kc) in self.pressed_keys.iter().take(6).enumerate() {
            report.keycodes[i] = *kc as u8;
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use Modifier::*;

    #[test]
    fn test_empty_report() {
        let mut builder = HidReportBuilder::new();
        let report = builder.apply(&[]);
        assert_eq!(report, HidReport::empty());
    }

    #[test]
    fn test_single_key_press() {
        let mut builder = HidReportBuilder::new();
        let report = builder.apply(&[EngineOutput::KeyDown(A)]);
        assert_eq!(report.modifiers, 0);
        assert_eq!(report.keycodes[0], A as u8);
        assert_eq!(report.keycodes[1], 0);
    }

    #[test]
    fn test_key_release_clears() {
        let mut builder = HidReportBuilder::new();
        builder.apply(&[EngineOutput::KeyDown(A)]);
        let report = builder.apply(&[EngineOutput::KeyUp(A)]);
        assert_eq!(report, HidReport::empty());
    }

    #[test]
    fn test_multiple_keys() {
        let mut builder = HidReportBuilder::new();
        builder.apply(&[EngineOutput::KeyDown(A)]);
        let report = builder.apply(&[EngineOutput::KeyDown(B)]);
        assert_eq!(report.keycodes[0], A as u8);
        assert_eq!(report.keycodes[1], B as u8);
    }

    #[test]
    fn test_modifier_sets_bitmask() {
        let mut builder = HidReportBuilder::new();
        let report = builder.apply(&[EngineOutput::ModifierDown(LeftShift)]);
        assert_eq!(report.modifiers, LeftShift as u8);
        assert_eq!(report.keycodes, [0; 6]);
    }

    #[test]
    fn test_shift_plus_key() {
        let mut builder = HidReportBuilder::new();
        builder.apply(&[EngineOutput::ModifierDown(LeftShift)]);
        let report = builder.apply(&[EngineOutput::KeyDown(A)]);
        assert_eq!(report.modifiers, LeftShift as u8);
        assert_eq!(report.keycodes[0], A as u8);
    }

    #[test]
    fn test_6kro_limit() {
        let mut builder = HidReportBuilder::new();
        let keys = [A, B, C, D, E, F, G];
        for k in &keys { builder.apply(&[EngineOutput::KeyDown(*k)]); }
        let report = builder.apply(&[]);
        assert_eq!(report.keycodes[0], A as u8);
        assert_eq!(report.keycodes[5], F as u8);
    }
}
