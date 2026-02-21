# Tangent: Software Keyboard Central — Design Document

**Date:** 2026-02-21
**Status:** Approved

## Problem

Split wireless keyboards (ZMK, QMK+wireless) have an inherent asymmetry: one half must act as the "central" controller, running all keymap logic and maintaining the host connection. This central half drains battery faster, and updating the keymap requires flashing firmware — a friction-heavy workflow involving build systems, bootloaders, and file transfers.

## Solution

Tangent is a **software keyboard central** — a desktop application that replaces the hardware brain of a split keyboard. Both keyboard halves become thin BLE peripherals that scan their matrix and transmit key events. All keymap logic (layers, hold-taps, combos, macros) runs on the PC, where compute is unlimited, updates are instant, and the editor *is* the runtime.

## Architecture

### System Overview

```
┌─────────────────────────────────────────────────────┐
│                    Tangent (PC)                      │
│                                                      │
│  ┌──────────────┐  ┌──────────┐  ┌───────────────┐  │
│  │ Keymap Engine │  │  Editor  │  │  HID Output   │  │
│  │              │  │   UI     │  │               │  │
│  │ - Layers     │  │ - Visual │  │ - uinput (Lin)│  │
│  │ - Hold-tap   │  │ - Live   │  │ - CGEvent(Mac)│  │
│  │ - Combos     │  │ - Config │  │ - SendInput(W)│  │
│  │ - Macros     │  │          │  │               │  │
│  └──────┬───────┘  └────┬─────┘  └───────┬───────┘  │
│         │               │                │           │
│  ┌──────┴───────────────┴────────────────┴───────┐  │
│  │           Peripheral Abstraction Layer          │  │
│  └──────────┬─────────────────────┬──────────────┘  │
└─────────────┼─────────────────────┼──────────────────┘
              │ BLE                  │ BLE
      ┌───────┴──────┐      ┌───────┴──────┐
      │  Left Half   │      │  Right Half  │
      │  (thin fw)   │      │  (thin fw)   │
      └──────────────┘      └──────────────┘
```

### Component Breakdown

**Thin Peripheral Firmware (MCU):**
- Matrix scanning
- Debouncing (5ms settling filter)
- BLE transmission of key events
- Profile storage (read/write from flash via GATT)
- Battery management and reporting
- Basic fallback keymap (activates when no central is connected)

**Tangent Desktop App (PC):**
- BLE central role (connects to both halves)
- Keymap engine (all key processing logic)
- HID injection into the OS
- Visual editor and live keyboard visualization
- Profile management and on-device sync
- Optional GitHub backup for profiles

---

## Peripheral Abstraction Layer

The boundary between firmware and software. Defines a firmware-agnostic event interface so the keymap engine works with any peripheral implementation.

### Event Model

```rust
enum KeyState { Pressed, Released }
enum Half { Left, Right }

struct KeyEvent {
    half: Half,
    position: u8,       // linear key index (0-based)
    state: KeyState,
    timestamp_ms: u32,  // peripheral's local clock
}

enum PeripheralEvent {
    Key(KeyEvent),
    BatteryLevel { half: Half, percent: u8 },
    Connected { half: Half },
    Disconnected { half: Half },
}
```

### Transport Adapters

Each firmware type gets a transport adapter that translates its BLE protocol into `PeripheralEvent`:

**Phase 1 — ZMK Adapter:**
- Implements the ZMK central BLE role using `btleplug`
- Connects to stock ZMK peripherals (which advertise the ZMK split service UUID)
- Translates ZMK's binary key position messages into `KeyEvent`
- Proves the software-central concept with existing firmware and keyboards

**Phase 2 — Custom Embassy Adapter:**
- Connects to Tangent's custom firmware via a purpose-built GATT service
- Supports profile read/write over BLE
- Same `PeripheralEvent` output — the keymap engine doesn't change

### Connection State Machine

```
Discovery → Pairing → Connected → Active
                         ↕
                    Reconnecting (auto-retry with backoff)
                         ↓
                    Disconnected → Fallback keymap activates on MCU
```

---

## BLE Communication

### Transport Details

**USB (CDC/ACM serial):** Via the `serialport` Rust crate. Fast, reliable, used for initial setup and profile transfers.

**BLE:** Via the `btleplug` Rust crate.
- Service UUID: TBD (custom for Tangent firmware; ZMK's UUID for Phase 1)
- Key event characteristic: notifications from peripheral → central
- Profile characteristic: read/write for on-device profile storage

### Profile Transfer Over BLE

BLE GATT has limited payload sizes. Profile transfer uses chunked reads/writes:

```
Tangent: READ_PROFILE_START
MCU:     PROFILE_CHUNK { offset: 0, data: [512 bytes] }
MCU:     PROFILE_CHUNK { offset: 512, data: [512 bytes] }
...
MCU:     PROFILE_COMPLETE { total_size: N, checksum: CRC32 }
```

With BLE 5.0 MTU negotiation, a 50KB profile transfers in ~2-3 seconds. Tangent caches the profile locally after first read and only syncs diffs.

---

## Keymap Engine

Receives `KeyEvent`s from the PAL and produces HID reports.

### Processing Pipeline

```
KeyEvent (from PAL)
    ↓
Position Resolver     Maps (half, position) → unified key index
    ↓
Combo Detector        Watches for simultaneous key presses within timeout
    ↓
Behavior Processor    Evaluates the binding at this key/layer:
    ├─ key_press       → immediate HID keycode
    ├─ hold_tap        → timer-based decision (hold vs tap)
    ├─ layer_toggle    → modify active layer stack
    ├─ macro           → emit sequence of HID events
    └─ custom          → user-defined script (future)
    ↓
Layer Stack           Maintains active layers, resolves which binding applies
    ↓
HID Report Builder    Aggregates active keycodes into 6KRO or NKRO reports
    ↓
OS HID Injection      uinput (Linux) / CGEvent (macOS) / SendInput (Windows)
```

### Timing

The engine uses the peripheral's `timestamp_ms` for event ordering (accounting for BLE jitter) and local high-resolution timers for hold-tap/combo decisions.

Latency budget:
- BLE transmission: ~4ms
- Engine processing: <1ms
- HID injection: ~1ms
- **Total: ~6ms** (imperceptible for typing)

---

## Profile Format & Storage

### On-Device Storage (Primary)

Profiles are stored on the keyboard's MCU flash (nRF52840 has 1MB). When you connect to any computer running Tangent, it reads the profile from the keyboard. Your settings travel with your hardware.

### Profile Format (JSON)

```json
{
  "version": 1,
  "name": "Corne Daily Driver",
  "keyboard": {
    "type": "corne",
    "keys_per_half": 21,
    "layout": {
      "keys": [
        { "x": 0, "y": 0, "w": 100, "h": 100, "r": 0 },
        ...
      ]
    }
  },
  "layers": [
    {
      "name": "Base",
      "bindings": ["tab", "q", "w", "e", "r", "t", ...]
    },
    {
      "name": "Lower",
      "bindings": ["~", "!", "@", "#", "$", "%", ...]
    }
  ],
  "behaviors": {
    "hold_taps": [
      {
        "position": 15,
        "layer": "Base",
        "tap": "a",
        "hold": "lshift",
        "timeout_ms": 200,
        "flavor": "balanced"
      }
    ],
    "combos": [
      {
        "name": "caps_word",
        "keys": [24, 35],
        "action": "caps_word",
        "timeout_ms": 50
      }
    ],
    "macros": []
  },
  "app_profiles": {
    "vscode": { "auto_layer": "Coding" },
    "firefox": { "auto_layer": "Browser" }
  }
}
```

### Local Cache

```
~/.config/tangent/
├── profile.json          # Cached copy of active profile
├── profiles/             # Multiple profiles (for multiple keyboards)
│   ├── corne-daily.json
│   └── corne-gaming.json
└── settings.json         # App preferences
```

### Optional GitHub Backup

Opt-in cloud sync: connect a GitHub account, Tangent pushes profile changes to a private `tangent-config` repo. Provides backup and cross-machine sync as an optional layer on top of on-device storage.

---

## Application UX

### Three Runtime States

**Tray Mode:** No window visible. Keymap engine runs in the background. Tray icon shows connection status:
- Green: both halves connected
- Yellow: one half connected
- Red: disconnected

Right-click menu: quick layer switch, battery status, open Overlay, open Editor.

**Overlay Mode:** Minimal, floating, always-on-top window showing just the keyboard SVG with live key press highlighting. Adjustable opacity. Shows active layer and WPM. Hotkey toggle (e.g., `Ctrl+Shift+T`). Click a key to jump to Editor Mode.

```
┌───────────────────────────────────────┐
│              Keyboard SVG              │
│     (live key presses highlighted)     │
│                                        │
│   [Layer: Base]  [WPM: 82]  [⚙]      │
└───────────────────────────────────────┘
```

**Editor Mode:** Full configuration window with sidebar navigation and contextual panels.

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
│  Gaming  │                                           │
│  [+ Add] │                                           │
│          ├──────────────────────────────────────────┤
│  ------  │                                           │
│  Apps    │    Context Panel                          │
│  Stats   │    (behavior config / stats / app rules)  │
│  Settings│                                           │
│          │                                           │
└──────────┴──────────────────────────────────────────┘
```

### Mode Transitions

```
Tray (engine running, no window)
  ├── Hotkey → Overlay
  │             ├── Click key / gear → Editor
  │             │                       └── Close → Overlay
  │             └── Hotkey → Tray
  └── Right-click "Open Editor" → Editor
                                    └── Close → Tray
```

### Visual Editor Features

- **Key binding colors:** Neutral (keypress), Blue (layer), Purple (dual-role), Green (macro), Orange (combo), Dim (transparent)
- **Behavior config panel:** Contextual editor for the selected key's binding type, timeout, flavor
- **Per-app auto-layers:** Detect focused application, auto-switch layers
- **Stats dashboard:** Typing heatmap, WPM tracking, key usage frequency

---

## Technical Stack

### Frontend (React)
- **Framework:** React (via Tauri webview)
- **Styling:** Tailwind CSS + shadcn/ui
- **State Management:** Zustand + Immer
- **Icons:** Lucide React
- **Data Fetching:** TanStack Query (GitHub API)
- **Layout:** React Resizable Panels
- **Keyboard Rendering:** SVG (custom component)

### Backend (Rust / Tauri)
- **Desktop Framework:** Tauri v2
- **USB Serial:** `serialport`
- **BLE:** `btleplug`
- **Keymap Engine:** Custom Rust implementation
- **HID Injection:** `evdev` (Linux uinput), platform-specific for macOS/Windows
- **Profile Storage:** JSON serialization via `serde`

### Firmware (Rust / Embassy) — Phase 2
- **Framework:** Embassy (async embedded Rust)
- **Target MCU:** nRF52840 (reference platform)
- **BLE Stack:** `nrf-softdevice`
- **Build:** Cargo + `probe-rs` for flashing

### Phase 1 Firmware
- Stock ZMK peripheral firmware (no custom firmware needed)
- Tangent implements the ZMK central BLE role

---

## Implementation Phases

### Phase 1: Prove the Concept
- Tangent connects to ZMK peripherals via BLE (ZMK adapter)
- Keymap engine runs basic key_press and layer_toggle behaviors
- HID injection on Linux (uinput)
- Minimal CLI/logging UI (no visual editor yet)

### Phase 2: Core Editor
- Visual keyboard rendering (SVG)
- Editor Mode with binding picker
- Hold-tap and combo support in the keymap engine
- Profile save/load (local files)

### Phase 3: Full Desktop App
- Tauri app with Tray + Overlay + Editor modes
- Tailwind + shadcn/ui styling
- Per-app auto-layer switching
- On-device profile storage (requires custom BLE characteristic — may need ZMK module or move to Phase 4)

### Phase 4: Custom Firmware
- Embassy firmware for nRF52840
- Custom BLE protocol (Tangent adapter)
- On-device profile read/write via GATT
- Fallback keymap on MCU

### Phase 5: Polish
- macOS and Windows HID injection
- GitHub profile backup
- Stats dashboard (heatmap, WPM)
- Profile sharing / export

---

## Open Questions (to resolve during implementation)

1. **ZMK split protocol details:** Need to trace the exact BLE GATT service and message format from ZMK source code to implement the Phase 1 adapter.
2. **Per-app detection:** Platform-specific APIs for detecting the focused application window. Needs investigation per OS.
3. **Latency testing:** Need real-world measurements of BLE → engine → HID injection total latency. Target: <10ms.
4. **Flash storage layout:** How to partition the nRF52840 flash between firmware and profile storage in Phase 4.

---

## Credits

- **ZMK Firmware & Studio** — for the peripheral firmware (Phase 1) and protocol research
- **Nick Coutsos** — for proving that visual keymap editing works
- **Embassy** — for making embedded Rust practical
