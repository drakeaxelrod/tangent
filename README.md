# Tangent [ˈtanɡɛnt]

### **The Software Brain for Your Split Keyboard.**

**Tangent** is a desktop application that replaces the hardware central controller of a split wireless keyboard. Both keyboard halves become thin BLE peripherals — all keymap logic (layers, hold-taps, combos, macros) runs on your PC, where compute is unlimited, updates are instant, and the editor *is* the runtime.

No flashing. No build systems. No firmware updates. Just plug in (or connect over BLE) and your keyboard works.

---

## **How It Works**

```
┌──────────┐  BLE  ┌─────────────────────────┐  HID   ┌────────┐
│ Left Half│──────→│       Tangent (PC)       │──────→│   OS   │
│          │       │                          │        │        │
│Right Half│──────→│  Keymap Engine + Editor  │        │        │
│          │  BLE  │                          │        │        │
└──────────┘       └─────────────────────────┘        └────────┘
```

Both keyboard halves scan their key matrix, debounce, and transmit key events over BLE. Tangent receives these events, runs the full keymap engine, and injects HID reports into the OS.

**Why this is better:**
- **Battery life:** Neither half is the power-hungry "central." Both are low-power peripherals.
- **Instant config changes:** Edit your keymap in the UI — changes apply immediately, no flashing.
- **Unlimited compute:** Complex macros, per-app layer switching, typing heatmaps — trivial on a PC, impossible on an MCU.
- **Your settings travel with your keyboard:** Profiles are stored on the keyboard's flash. Connect to any PC running Tangent and your layout is there.

---

## **The Firmware**

Each keyboard half runs thin firmware responsible for:

| Firmware (MCU) | Tangent (PC) |
|---|---|
| Matrix scanning | Layers & layer switching |
| Debouncing (5ms filter) | Hold-tap / mod-tap timing |
| BLE transmission | Combos & macros |
| Fallback keymap (when PC is off) | Per-app auto-layers |
| Profile storage (flash) | Heatmaps, WPM, stats |
| Battery management | Visual editor & HID injection |

### **Phased Firmware Strategy**

**Phase 1 — ZMK Peripherals:** Both halves run stock ZMK peripheral firmware. Tangent implements the ZMK central BLE role. This lets us prove the software-central concept using existing firmware and the 100+ keyboards ZMK already supports.

**Phase 2 — Custom Firmware (Embassy/Rust):** Purpose-built thin peripheral firmware in Rust using the Embassy async embedded framework. Custom BLE protocol optimized for Tangent, with on-device profile storage. Targets the nRF52840 (nice!nano v2) as the reference platform.

The PC-side keymap engine is identical in both phases — a **Peripheral Abstraction Layer** normalizes events from any firmware into a common format:

```rust
struct KeyEvent {
    half: Half,           // Left or Right
    position: u8,         // Key index (0-based)
    state: KeyState,      // Pressed or Released
    timestamp_ms: u32,    // Peripheral clock
}
```

---

## **The Keymap Engine**

All key processing runs on the PC in Rust (inside the Tauri backend):

```
KeyEvent (from BLE)
    ↓
Position Resolver     → Unified key index from (half, position)
    ↓
Combo Detector        → Simultaneous key press detection
    ↓
Behavior Processor    → Evaluates binding at this key/layer:
    ├─ key_press       → Immediate HID keycode
    ├─ hold_tap        → Timer-based hold vs tap decision
    ├─ layer_toggle    → Modify active layer stack
    ├─ macro           → Emit sequence of HID events
    └─ custom          → User-defined logic (future)
    ↓
HID Report Builder    → 6KRO or NKRO report
    ↓
OS Injection          → uinput (Linux) / CGEvent (macOS) / SendInput (Windows)
```

**Latency budget:** BLE ~4ms + engine <1ms + HID injection ~1ms = **~6ms total** (imperceptible for typing).

---

## **Profile Storage**

Profiles are stored **on the keyboard's MCU flash** (nRF52840 has 1MB; a profile is ~20-50KB). When you connect to any computer running Tangent, it reads the profile from the keyboard. Your settings travel with your hardware.

### **Profile Format (JSON)**

```json
{
  "name": "Corne Daily Driver",
  "keyboard": {
    "type": "corne",
    "keys_per_half": 21,
    "layout": { "keys": [{ "x": 0, "y": 0, "w": 100, "h": 100 }] }
  },
  "layers": [
    { "name": "Base", "bindings": ["tab", "q", "w", "e", "r", "t", "..."] },
    { "name": "Lower", "bindings": ["~", "!", "@", "#", "$", "%", "..."] }
  ],
  "behaviors": {
    "hold_taps": [
      { "position": 15, "tap": "a", "hold": "lshift", "timeout_ms": 200, "flavor": "balanced" }
    ],
    "combos": [
      { "keys": [24, 35], "action": "caps_word", "timeout_ms": 50 }
    ]
  },
  "app_profiles": {
    "vscode": { "auto_layer": "Coding" },
    "firefox": { "auto_layer": "Browser" }
  }
}
```

**Optional:** GitHub backup via a private `tangent-config` repo for cloud sync across machines.

---

## **Application UX**

Tangent has three runtime states:

### **Tray Mode** (default)
No window. Keymap engine runs silently. Tray icon shows connection status (green/yellow/red). Right-click for quick layer switching and battery status.

### **Overlay Mode** (visual HUD)
Minimal floating window, always-on-top, adjustable opacity:

```
┌───────────────────────────────────────┐
│              Keyboard SVG              │
│     (live key presses highlighted)     │
│                                        │
│   [Layer: Base]  [WPM: 82]  [⚙]      │
└───────────────────────────────────────┘
```

### **Editor Mode** (full configuration)

```
┌─────────────────────────────────────────────────────┐
│  Tangent — Editor                     [─] [□] [×]   │
├──────────┬──────────────────────────────────────────┤
│          │                                           │
│  Layers  │         Keyboard SVG                      │
│  ------  │    (click keys to edit bindings)          │
│  Base    │                                           │
│  Lower   │                                           │
│  Raise   │                                           │
│  [+ Add] │                                           │
│          ├──────────────────────────────────────────┤
│  Apps    │    Context Panel                          │
│  Stats   │    (behavior config / stats / settings)   │
│  Settings│                                           │
│          │                                           │
└──────────┴──────────────────────────────────────────┘
```

Changes apply instantly. No save-and-flash step.

### **Key Visualization**

| Color | Binding Type |
|---|---|
| Neutral | Regular keypress |
| Blue | Layer switch |
| Purple | Dual-role (hold-tap) |
| Green | Macro |
| Orange | Combo |
| Dim | Transparent (inherited) |

---

## **Technical Stack**

### **Frontend (React)**
- **Styling:** [Tailwind CSS](https://tailwindcss.com/) + [shadcn/ui](https://ui.shadcn.com/)
- **State Management:** [Zustand](https://github.com/pmndrs/zustand) + [Immer](https://immerjs.github.io/immer/)
- **Icons:** [Lucide React](https://lucide.dev/)
- **Layout:** [React Resizable Panels](https://github.com/bvaughn/react-resizable-panels)
- **Keyboard Rendering:** SVG (custom component)

### **Backend (Rust / Tauri)**
- **Desktop Framework:** [Tauri v2](https://tauri.app/)
- **BLE:** [`btleplug`](https://crates.io/crates/btleplug)
- **USB Serial:** [`serialport`](https://crates.io/crates/serialport)
- **Keymap Engine:** Custom Rust implementation
- **HID Injection:** [`evdev`](https://crates.io/crates/evdev) (Linux), platform-specific for macOS/Windows
- **Serialization:** [`serde`](https://crates.io/crates/serde) + [`serde_json`](https://crates.io/crates/serde_json)

### **Firmware (Phase 2 — Rust / Embassy)**
- **Framework:** [Embassy](https://embassy.dev/)
- **Target:** nRF52840 (nice!nano v2)
- **BLE:** [`nrf-softdevice`](https://crates.io/crates/nrf-softdevice)

---

## **Development**

### **Prerequisites**

- **Rust:** `1.75+`
- **Node.js:** `LTS`
- **pnpm:** `9+`
- **Hardware (for testing):** Split keyboard with ZMK peripheral firmware (Phase 1) or nRF52840 dev board (Phase 2)

### **Setup**

```bash
git clone https://github.com/your-username/tangent.git
cd tangent
pnpm install
pnpm tauri dev
```

---

## **Credits**

- **ZMK:** For the peripheral firmware foundation (Phase 1) and years of split keyboard innovation.
- **Embassy:** For making embedded Rust practical.
- **Nick Coutsos:** For proving visual keymap editing works with the [Keymap Editor](https://github.com/nickcoutsos/keymap-editor).
- **The mechanical keyboard community:** For demanding better tools.
