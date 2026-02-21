use evdev::{uinput::VirtualDeviceBuilder, AttributeSet, Key, InputEvent, EventType};
use super::super::engine::hid_report::HidReport;

/// Maps our HID keycode (USB usage page) to Linux evdev key codes.
fn hid_to_evdev(hid_code: u8) -> Option<Key> {
    match hid_code {
        0x04 => Some(Key::KEY_A),
        0x05 => Some(Key::KEY_B),
        0x06 => Some(Key::KEY_C),
        0x07 => Some(Key::KEY_D),
        0x08 => Some(Key::KEY_E),
        0x09 => Some(Key::KEY_F),
        0x0A => Some(Key::KEY_G),
        0x0B => Some(Key::KEY_H),
        0x0C => Some(Key::KEY_I),
        0x0D => Some(Key::KEY_J),
        0x0E => Some(Key::KEY_K),
        0x0F => Some(Key::KEY_L),
        0x10 => Some(Key::KEY_M),
        0x11 => Some(Key::KEY_N),
        0x12 => Some(Key::KEY_O),
        0x13 => Some(Key::KEY_P),
        0x14 => Some(Key::KEY_Q),
        0x15 => Some(Key::KEY_R),
        0x16 => Some(Key::KEY_S),
        0x17 => Some(Key::KEY_T),
        0x18 => Some(Key::KEY_U),
        0x19 => Some(Key::KEY_V),
        0x1A => Some(Key::KEY_W),
        0x1B => Some(Key::KEY_X),
        0x1C => Some(Key::KEY_Y),
        0x1D => Some(Key::KEY_Z),
        0x1E => Some(Key::KEY_1),
        0x1F => Some(Key::KEY_2),
        0x20 => Some(Key::KEY_3),
        0x21 => Some(Key::KEY_4),
        0x22 => Some(Key::KEY_5),
        0x23 => Some(Key::KEY_6),
        0x24 => Some(Key::KEY_7),
        0x25 => Some(Key::KEY_8),
        0x26 => Some(Key::KEY_9),
        0x27 => Some(Key::KEY_0),
        0x28 => Some(Key::KEY_ENTER),
        0x29 => Some(Key::KEY_ESC),
        0x2A => Some(Key::KEY_BACKSPACE),
        0x2B => Some(Key::KEY_TAB),
        0x2C => Some(Key::KEY_SPACE),
        0x2D => Some(Key::KEY_MINUS),
        0x2E => Some(Key::KEY_EQUAL),
        0x2F => Some(Key::KEY_LEFTBRACE),
        0x30 => Some(Key::KEY_RIGHTBRACE),
        0x33 => Some(Key::KEY_SEMICOLON),
        0x34 => Some(Key::KEY_APOSTROPHE),
        0x35 => Some(Key::KEY_GRAVE),
        0x36 => Some(Key::KEY_COMMA),
        0x37 => Some(Key::KEY_DOT),
        0x38 => Some(Key::KEY_SLASH),
        _ => None,
    }
}

/// Modifier bitmask bits to evdev keys.
fn modifier_bits_to_keys(modifiers: u8) -> Vec<(Key, bool)> {
    let mappings = [
        (0x01, Key::KEY_LEFTCTRL),
        (0x02, Key::KEY_LEFTSHIFT),
        (0x04, Key::KEY_LEFTALT),
        (0x08, Key::KEY_LEFTMETA),
        (0x10, Key::KEY_RIGHTCTRL),
        (0x20, Key::KEY_RIGHTSHIFT),
        (0x40, Key::KEY_RIGHTALT),
        (0x80, Key::KEY_RIGHTMETA),
    ];
    mappings
        .iter()
        .map(|(bit, key)| (*key, modifiers & bit != 0))
        .collect()
}

pub struct UinputOutput {
    device: evdev::uinput::VirtualDevice,
    last_report: HidReport,
}

impl UinputOutput {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut keys = AttributeSet::<Key>::new();
        // Register all keys we might emit
        for code in 0x04..=0x38u8 {
            if let Some(key) = hid_to_evdev(code) {
                keys.insert(key);
            }
        }
        // Modifiers
        keys.insert(Key::KEY_LEFTCTRL);
        keys.insert(Key::KEY_LEFTSHIFT);
        keys.insert(Key::KEY_LEFTALT);
        keys.insert(Key::KEY_LEFTMETA);
        keys.insert(Key::KEY_RIGHTCTRL);
        keys.insert(Key::KEY_RIGHTSHIFT);
        keys.insert(Key::KEY_RIGHTALT);
        keys.insert(Key::KEY_RIGHTMETA);

        let device = VirtualDeviceBuilder::new()?
            .name("Tangent Virtual Keyboard")
            .with_keys(&keys)?
            .build()?;

        log::info!("uinput virtual keyboard created: Tangent Virtual Keyboard");

        Ok(Self {
            device,
            last_report: HidReport::empty(),
        })
    }

    /// Write a new HID report. Diffs against the last report to emit
    /// only the key down/up events that changed.
    pub fn write_report(&mut self, report: &HidReport) -> Result<(), Box<dyn std::error::Error>> {
        let mut events = Vec::new();

        // Diff modifiers
        let old_mods = modifier_bits_to_keys(self.last_report.modifiers);
        let new_mods = modifier_bits_to_keys(report.modifiers);
        for ((key, was_pressed), (_, is_pressed)) in old_mods.iter().zip(new_mods.iter()) {
            if was_pressed != is_pressed {
                let value = if *is_pressed { 1 } else { 0 };
                events.push(InputEvent::new(EventType::KEY, key.code(), value));
            }
        }

        // Diff keycodes
        let old_keys: Vec<u8> = self.last_report.keycodes.iter().copied().filter(|k| *k != 0).collect();
        let new_keys: Vec<u8> = report.keycodes.iter().copied().filter(|k| *k != 0).collect();

        // Keys released (in old but not in new)
        for kc in &old_keys {
            if !new_keys.contains(kc) {
                if let Some(evdev_key) = hid_to_evdev(*kc) {
                    events.push(InputEvent::new(EventType::KEY, evdev_key.code(), 0));
                }
            }
        }

        // Keys pressed (in new but not in old)
        for kc in &new_keys {
            if !old_keys.contains(kc) {
                if let Some(evdev_key) = hid_to_evdev(*kc) {
                    events.push(InputEvent::new(EventType::KEY, evdev_key.code(), 1));
                }
            }
        }

        if !events.is_empty() {
            // SYN_REPORT to flush
            events.push(InputEvent::new(EventType::SYNCHRONIZATION, 0, 0));
            self.device.emit(&events)?;
        }

        self.last_report = report.clone();
        Ok(())
    }
}
