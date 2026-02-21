# Phase 1: Prove the Concept — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a working vertical slice where simulated key events flow through the keymap engine, produce HID output on Linux, and display live status in a Tauri desktop window.

**Architecture:** Tauri v2 desktop app. Rust backend runs the keymap engine and HID injection. React frontend shows connection status and live key events. A mock peripheral adapter simulates key presses for development without hardware. BLE integration comes in a later plan.

**Tech Stack:** Tauri v2, Rust (tokio, serde, evdev), React 19, TypeScript, Zustand, Tailwind CSS, shadcn/ui

**Reference Docs:**
- Design: `docs/plans/2026-02-21-tangent-software-central-design.md`
- Tauri v2 docs: https://v2.tauri.app/
- evdev crate: https://docs.rs/evdev/

---

### Task 1: Git Init + Tauri v2 Scaffolding

**Files:**
- Create: `.git/` (via git init)
- Modify: `package.json` (add @tauri-apps/cli, @tauri-apps/api, scripts)
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/capabilities/default.json`
- Modify: `.gitignore` (add Rust/Tauri patterns)
- Modify: `vite.config.ts` (add Tauri host/port config)

**Step 1: Initialize git**

```bash
cd /home/draxel/Projects/tangent
git init
git add -A
git commit -m "chore: initial vite + react scaffold"
```

**Step 2: Install Tauri CLI and API**

```bash
pnpm add -D @tauri-apps/cli
pnpm add @tauri-apps/api
```

**Step 3: Initialize Tauri in the project**

Run `pnpm tauri init` and provide these values:
- App name: `tangent`
- Window title: `Tangent`
- Web assets path: `../dist`
- Dev server URL: `http://localhost:5173`
- Frontend dev command: `pnpm dev`
- Frontend build command: `pnpm build`

If `tauri init` doesn't work interactively, create the files manually (see Step 4).

**Step 4: Configure src-tauri/Cargo.toml**

Replace the generated `src-tauri/Cargo.toml` with:

```toml
[package]
name = "tangent"
version = "0.1.0"
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full"] }
evdev = { version = "0.12", features = ["tokio"] }
log = "0.4"
env_logger = "0.11"

[profile.dev]
incremental = true

[profile.release]
strip = true
lto = true
```

**Step 5: Create src-tauri/build.rs**

```rust
fn main() {
    tauri_build::build()
}
```

**Step 6: Create src-tauri/src/main.rs**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tangent_lib::run()
}
```

**Step 7: Create src-tauri/src/lib.rs**

```rust
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Tangent is running.", name)
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
```

**Step 8: Create src-tauri/tauri.conf.json**

```json
{
  "$schema": "https://raw.githubusercontent.com/tauri-apps/tauri/dev/crates/tauri-config-schema/schema.json",
  "productName": "Tangent",
  "version": "0.1.0",
  "identifier": "dev.tangent.app",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "beforeBuildCommand": "pnpm build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "Tangent",
        "width": 1000,
        "height": 700,
        "resizable": true,
        "fullscreen": false,
        "decorations": false,
        "transparent": false
      }
    ],
    "security": {
      "csp": null
    }
  }
}
```

Note: `decorations: false` removes the OS title bar. We implement a custom one in Task 2.

**Step 9: Create src-tauri/capabilities/default.json**

```json
{
  "identifier": "default",
  "description": "Default capability for Tangent",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:event:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "core:window:allow-close",
    "core:window:allow-minimize",
    "core:window:allow-maximize",
    "core:window:allow-toggle-maximize",
    "core:window:allow-unminimize",
    "core:window:allow-set-always-on-top",
    "core:window:allow-start-dragging",
    "core:window:allow-is-maximized",
    "core:window:allow-set-size",
    "core:window:allow-set-position"
  ]
}
```

**Step 10: Update .gitignore**

Append Rust/Tauri patterns:

```
# Rust
src-tauri/target/
```

**Step 11: Update vite.config.ts for Tauri**

```typescript
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react-swc'

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
})
```

**Step 12: Add tauri script to package.json**

Add to the `"scripts"` section:

```json
"tauri": "tauri"
```

**Step 13: Verify it works**

```bash
pnpm tauri dev
```

Expected: A desktop window opens showing the Vite + React counter demo. The Rust backend compiles (first run takes a while).

**Step 14: Commit**

```bash
git add -A
git commit -m "chore: add Tauri v2 scaffolding with Rust backend"
```

---

### Task 2: Tailwind CSS + shadcn/ui Setup

**Files:**
- Modify: `package.json` (add tailwind, shadcn deps)
- Create: `src/lib/utils.ts`
- Create: `components.json`
- Modify: `src/index.css` (tailwind directives)
- Modify: `tsconfig.app.json` (path aliases)
- Modify: `vite.config.ts` (path aliases)
- Create: `src/components/title-bar.tsx` (custom window chrome)
- Modify: `src/App.tsx` (replace boilerplate, add title bar)
- Delete: `src/App.css` (no longer needed)

**Step 1: Install Tailwind CSS v4**

```bash
pnpm add tailwindcss @tailwindcss/vite
```

**Step 2: Add Tailwind plugin to vite.config.ts**

```typescript
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react-swc'
import tailwindcss from '@tailwindcss/vite'
import path from 'path'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
  },
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
})
```

**Step 3: Replace src/index.css with Tailwind directives**

```css
@import "tailwindcss";
```

**Step 4: Add path aliases to tsconfig.app.json**

Add to `compilerOptions`:

```json
"baseUrl": ".",
"paths": {
  "@/*": ["./src/*"]
}
```

**Step 5: Initialize shadcn/ui**

```bash
pnpm dlx shadcn@latest init
```

Select: New York style, Zinc color, CSS variables enabled. If interactive prompts are an issue, create the `components.json` manually:

```json
{
  "$schema": "https://ui.shadcn.com/schema.json",
  "style": "new-york",
  "rsc": false,
  "tsx": true,
  "tailwind": {
    "config": "",
    "css": "src/index.css",
    "baseColor": "zinc",
    "cssVariables": true
  },
  "aliases": {
    "components": "@/components",
    "utils": "@/lib/utils",
    "ui": "@/components/ui",
    "lib": "@/lib",
    "hooks": "@/hooks"
  },
  "iconLibrary": "lucide"
}
```

**Step 6: Create src/lib/utils.ts**

```typescript
import { clsx, type ClassValue } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}
```

Install the utility deps:

```bash
pnpm add clsx tailwind-merge
```

**Step 7: Install lucide-react**

```bash
pnpm add lucide-react
```

**Step 8: Delete src/App.css**

Remove the file — all styling is via Tailwind now.

**Step 9: Create src/components/title-bar.tsx (custom window chrome)**

Since `decorations: false` removes the OS title bar, we build our own with drag region, minimize, maximize, and close buttons:

```tsx
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Minus, Square, X } from 'lucide-react'

export function TitleBar() {
  const appWindow = getCurrentWindow()

  return (
    <div
      data-tauri-drag-region
      className="h-8 flex items-center justify-between bg-zinc-900 select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 px-3">
        <span data-tauri-drag-region className="text-xs font-semibold text-zinc-400 tracking-wide">
          TANGENT
        </span>
      </div>

      <div className="flex h-full">
        <button
          onClick={() => appWindow.minimize()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-zinc-700 transition-colors"
        >
          <Minus className="w-3.5 h-3.5 text-zinc-400" />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-zinc-700 transition-colors"
        >
          <Square className="w-3 h-3 text-zinc-400" />
        </button>
        <button
          onClick={() => appWindow.close()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-red-600 transition-colors"
        >
          <X className="w-3.5 h-3.5 text-zinc-400" />
        </button>
      </div>
    </div>
  )
}
```

The `data-tauri-drag-region` attribute makes that element a window drag handle. The three buttons call Tauri window APIs which are permitted by the capabilities we configured in Task 1.

**Step 10: Replace src/App.tsx with a minimal dark shell + title bar**

```tsx
import { TitleBar } from '@/components/title-bar'

function App() {
  return (
    <div className="h-screen flex flex-col bg-zinc-950 text-zinc-100">
      <TitleBar />
      <div className="flex-1 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold tracking-tight">Tangent</h1>
          <p className="text-zinc-400 mt-2">Software keyboard central</p>
        </div>
      </div>
    </div>
  )
}

export default App
```

**Step 11: Remove unused assets**

Delete `src/assets/react.svg` and `public/vite.svg` — we don't need the boilerplate logos.

**Step 12: Verify**

```bash
pnpm tauri dev
```

Expected: Desktop window with NO OS title bar. Custom title bar at top with "TANGENT" label, minimize/maximize/close buttons. Window is draggable by the title bar. Dark background with "Tangent" heading.

**Step 12: Commit**

```bash
git add -A
git commit -m "chore: add Tailwind CSS v4 + shadcn/ui setup"
```

---

### Task 3: Zustand Store + Tauri Event Bridge

**Files:**
- Create: `src/stores/engine-store.ts`
- Create: `src/hooks/use-tauri-events.ts`
- Modify: `src/App.tsx` (wire up store)

**Step 1: Install zustand and immer**

```bash
pnpm add zustand immer
```

**Step 2: Create src/stores/engine-store.ts**

This store holds the live state from the Rust backend:

```typescript
import { create } from 'zustand'
import { immer } from 'zustand/middleware/immer'

export type ConnectionStatus = 'disconnected' | 'scanning' | 'connected'
export type Half = 'left' | 'right'

export interface KeyEventLog {
  half: Half
  position: number
  state: 'pressed' | 'released'
  timestamp: number
}

interface EngineState {
  status: ConnectionStatus
  activeLayer: string
  recentKeys: KeyEventLog[]
  batteryLeft: number | null
  batteryRight: number | null

  setStatus: (status: ConnectionStatus) => void
  setActiveLayer: (layer: string) => void
  addKeyEvent: (event: KeyEventLog) => void
  setBattery: (half: Half, percent: number) => void
}

export const useEngineStore = create<EngineState>()(
  immer((set) => ({
    status: 'disconnected',
    activeLayer: 'Base',
    recentKeys: [],
    batteryLeft: null,
    batteryRight: null,

    setStatus: (status) => set((state) => { state.status = status }),
    setActiveLayer: (layer) => set((state) => { state.activeLayer = layer }),
    addKeyEvent: (event) => set((state) => {
      state.recentKeys.unshift(event)
      if (state.recentKeys.length > 50) state.recentKeys.pop()
    }),
    setBattery: (half, percent) => set((state) => {
      if (half === 'left') state.batteryLeft = percent
      else state.batteryRight = percent
    }),
  }))
)
```

**Step 3: Create src/hooks/use-tauri-events.ts**

Listens to Tauri events from the Rust backend and updates the store:

```typescript
import { useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import { useEngineStore, type KeyEventLog, type ConnectionStatus } from '@/stores/engine-store'

export function useTauriEvents() {
  const { setStatus, setActiveLayer, addKeyEvent } = useEngineStore()

  useEffect(() => {
    const listeners = [
      listen<ConnectionStatus>('connection-status', (event) => {
        setStatus(event.payload)
      }),
      listen<string>('active-layer', (event) => {
        setActiveLayer(event.payload)
      }),
      listen<KeyEventLog>('key-event', (event) => {
        addKeyEvent(event.payload)
      }),
    ]

    return () => {
      listeners.forEach((p) => p.then((unlisten) => unlisten()))
    }
  }, [setStatus, setActiveLayer, addKeyEvent])
}
```

**Step 4: Wire up in App.tsx**

```tsx
import { useTauriEvents } from '@/hooks/use-tauri-events'
import { useEngineStore } from '@/stores/engine-store'

function App() {
  useTauriEvents()
  const status = useEngineStore((s) => s.status)

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100 flex items-center justify-center">
      <div className="text-center">
        <h1 className="text-2xl font-bold tracking-tight">Tangent</h1>
        <p className="text-zinc-400 mt-2">Software keyboard central</p>
        <p className="text-zinc-500 mt-4 text-sm">
          Status: <span className="text-zinc-300">{status}</span>
        </p>
      </div>
    </div>
  )
}

export default App
```

**Step 5: Verify**

```bash
pnpm tauri dev
```

Expected: App displays "Status: disconnected". No errors in console.

**Step 6: Commit**

```bash
git add -A
git commit -m "feat: add Zustand store and Tauri event bridge"
```

---

### Task 4: Rust Module Structure + PAL Types

**Files:**
- Create: `src-tauri/src/pal/mod.rs`
- Create: `src-tauri/src/pal/types.rs`
- Create: `src-tauri/src/pal/mock.rs`
- Create: `src-tauri/src/engine/mod.rs`
- Create: `src-tauri/src/hid/mod.rs`
- Modify: `src-tauri/src/lib.rs` (declare modules)

**Step 1: Create module directories**

Create the following directory structure under `src-tauri/src/`:

```
src-tauri/src/
├── main.rs
├── lib.rs
├── pal/
│   ├── mod.rs
│   ├── types.rs
│   └── mock.rs
├── engine/
│   └── mod.rs
└── hid/
    └── mod.rs
```

**Step 2: Create src-tauri/src/pal/types.rs**

The core event types from the design doc:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyState {
    Pressed,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Half {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyEvent {
    pub half: Half,
    pub position: u8,
    pub state: KeyState,
    pub timestamp_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PeripheralEvent {
    Key(KeyEvent),
    BatteryLevel { half: Half, percent: u8 },
    Connected { half: Half },
    Disconnected { half: Half },
}
```

**Step 3: Create src-tauri/src/pal/mod.rs**

```rust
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
```

**Step 4: Create src-tauri/src/pal/mock.rs (stub for now)**

```rust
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
```

**Step 5: Create src-tauri/src/engine/mod.rs (stub)**

```rust
// Keymap engine — implemented in Tasks 5-6
```

**Step 6: Create src-tauri/src/hid/mod.rs (stub)**

```rust
// HID output — implemented in Task 8
```

**Step 7: Update src-tauri/src/lib.rs to declare modules**

```rust
mod pal;
mod engine;
mod hid;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Tangent is running.", name)
}

pub fn run() {
    env_logger::init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
```

**Step 8: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: Compiles with no errors (warnings about unused modules are fine).

**Step 9: Commit**

```bash
git add -A
git commit -m "feat: add Rust module structure and PAL types"
```

---

### Task 5: Keymap Engine — Key Press + Layer Stack (TDD)

**Files:**
- Create: `src-tauri/src/engine/keymap.rs`
- Create: `src-tauri/src/engine/keycodes.rs`
- Modify: `src-tauri/src/engine/mod.rs`

This is the core of Tangent. We build it test-first.

**Step 1: Create src-tauri/src/engine/keycodes.rs**

A subset of USB HID keycodes (enough for a working demo):

```rust
/// USB HID keyboard usage codes (subset).
/// Full table: https://usb.org/sites/default/files/hut1_22.pdf (Section 10)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum KeyCode {
    None = 0x00,
    A = 0x04,
    B = 0x05,
    C = 0x06,
    D = 0x07,
    E = 0x08,
    F = 0x09,
    G = 0x0A,
    H = 0x0B,
    I = 0x0C,
    J = 0x0D,
    K = 0x0E,
    L = 0x0F,
    M = 0x10,
    N = 0x11,
    O = 0x12,
    P = 0x13,
    Q = 0x14,
    R = 0x15,
    S = 0x16,
    T = 0x17,
    U = 0x18,
    V = 0x19,
    W = 0x1A,
    X = 0x1B,
    Y = 0x1C,
    Z = 0x1D,
    Num1 = 0x1E,
    Num2 = 0x1F,
    Num3 = 0x20,
    Num4 = 0x21,
    Num5 = 0x22,
    Num6 = 0x23,
    Num7 = 0x24,
    Num8 = 0x25,
    Num9 = 0x26,
    Num0 = 0x27,
    Enter = 0x28,
    Escape = 0x29,
    Backspace = 0x2A,
    Tab = 0x2B,
    Space = 0x2C,
    Minus = 0x2D,
    Equal = 0x2E,
    LeftBracket = 0x2F,
    RightBracket = 0x30,
    Semicolon = 0x33,
    Quote = 0x34,
    Grave = 0x35,
    Comma = 0x36,
    Period = 0x37,
    Slash = 0x38,
}

/// USB HID modifier bit flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Modifier {
    LeftCtrl  = 0x01,
    LeftShift = 0x02,
    LeftAlt   = 0x04,
    LeftGui   = 0x08,
    RightCtrl = 0x10,
    RightShift = 0x20,
    RightAlt  = 0x40,
    RightGui  = 0x80,
}
```

**Step 2: Create src-tauri/src/engine/keymap.rs — types and tests first**

Write the failing tests before the implementation:

```rust
use super::keycodes::{KeyCode, Modifier};

/// What a key binding does when activated.
#[derive(Debug, Clone, PartialEq)]
pub enum Binding {
    /// Emit a keycode (e.g., the letter A).
    KeyPress(KeyCode),
    /// Emit a modifier (e.g., Left Shift).
    ModifierPress(Modifier),
    /// Activate a layer while held (momentary).
    MomentaryLayer(usize),
    /// Toggle a layer on/off.
    ToggleLayer(usize),
    /// Fall through to the layer below.
    Transparent,
    /// Do nothing.
    None,
}

/// The output of processing a key event.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineOutput {
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    ModifierDown(Modifier),
    ModifierUp(Modifier),
}

/// A single layer: a flat array of bindings indexed by key position.
#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    pub bindings: Vec<Binding>,
}

/// The full keymap: layers + runtime state.
pub struct KeymapEngine {
    layers: Vec<Layer>,
    /// Stack of active layer indices. Index 0 (base) is always active.
    active_layers: Vec<bool>,
    /// Total number of key positions (both halves combined).
    num_keys: usize,
    /// Track which keys are currently held (for release routing).
    held_bindings: Vec<Option<Binding>>,
}

impl KeymapEngine {
    pub fn new(layers: Vec<Layer>, num_keys: usize) -> Self {
        let num_layers = layers.len();
        let mut active_layers = vec![false; num_layers];
        if num_layers > 0 {
            active_layers[0] = true; // Base layer always active
        }
        Self {
            layers,
            active_layers,
            num_keys,
            held_bindings: vec![None; num_keys],
        }
    }

    /// Resolve which binding applies at a given position,
    /// checking from highest active layer down to base.
    pub fn resolve_binding(&self, position: usize) -> &Binding {
        for layer_idx in (0..self.layers.len()).rev() {
            if !self.active_layers[layer_idx] {
                continue;
            }
            if let Some(binding) = self.layers[layer_idx].bindings.get(position) {
                if *binding != Binding::Transparent {
                    return binding;
                }
            }
        }
        &Binding::None
    }

    /// Process a key press at a given unified position.
    /// Returns the engine outputs (key/modifier events).
    pub fn process_press(&mut self, position: usize) -> Vec<EngineOutput> {
        let binding = self.resolve_binding(position).clone();
        let mut outputs = Vec::new();

        match &binding {
            Binding::KeyPress(kc) => outputs.push(EngineOutput::KeyDown(*kc)),
            Binding::ModifierPress(m) => outputs.push(EngineOutput::ModifierDown(*m)),
            Binding::MomentaryLayer(idx) => {
                if let Some(active) = self.active_layers.get_mut(*idx) {
                    *active = true;
                }
            }
            Binding::ToggleLayer(idx) => {
                if let Some(active) = self.active_layers.get_mut(*idx) {
                    *active = !*active;
                }
            }
            Binding::Transparent | Binding::None => {}
        }

        self.held_bindings[position] = Some(binding);
        outputs
    }

    /// Process a key release at a given unified position.
    pub fn process_release(&mut self, position: usize) -> Vec<EngineOutput> {
        let mut outputs = Vec::new();

        if let Some(binding) = self.held_bindings[position].take() {
            match &binding {
                Binding::KeyPress(kc) => outputs.push(EngineOutput::KeyUp(*kc)),
                Binding::ModifierPress(m) => outputs.push(EngineOutput::ModifierUp(*m)),
                Binding::MomentaryLayer(idx) => {
                    if let Some(active) = self.active_layers.get_mut(*idx) {
                        *active = false;
                    }
                }
                // ToggleLayer does nothing on release (it toggled on press)
                _ => {}
            }
        }

        outputs
    }

    pub fn active_layer_name(&self) -> &str {
        // Return the name of the highest active layer
        for idx in (0..self.layers.len()).rev() {
            if self.active_layers[idx] {
                return &self.layers[idx].name;
            }
        }
        "None"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use Modifier::*;

    fn two_layer_keymap() -> KeymapEngine {
        // 6-key "keyboard": positions 0-5
        let base = Layer {
            name: "Base".into(),
            bindings: vec![
                Binding::KeyPress(Q),
                Binding::KeyPress(W),
                Binding::KeyPress(E),
                Binding::KeyPress(R),
                Binding::KeyPress(T),
                Binding::MomentaryLayer(1),
            ],
        };
        let lower = Layer {
            name: "Lower".into(),
            bindings: vec![
                Binding::KeyPress(Num1),
                Binding::KeyPress(Num2),
                Binding::KeyPress(Num3),
                Binding::Transparent,
                Binding::Transparent,
                Binding::Transparent,
            ],
        };
        KeymapEngine::new(vec![base, lower], 6)
    }

    #[test]
    fn test_basic_keypress() {
        let mut engine = two_layer_keymap();
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Q)]);
    }

    #[test]
    fn test_key_release() {
        let mut engine = two_layer_keymap();
        engine.process_press(0);
        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::KeyUp(Q)]);
    }

    #[test]
    fn test_momentary_layer_activation() {
        let mut engine = two_layer_keymap();
        // Hold the MomentaryLayer key (position 5)
        let out = engine.process_press(5);
        assert!(out.is_empty()); // Layer switch produces no HID output

        // Now press Q position — should get Num1 from lower layer
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Num1)]);

        // Active layer name should be "Lower"
        assert_eq!(engine.active_layer_name(), "Lower");
    }

    #[test]
    fn test_momentary_layer_deactivation() {
        let mut engine = two_layer_keymap();
        engine.process_press(5); // Hold MO key
        engine.process_press(0); // Press key on lower layer

        // Release MO key
        engine.process_release(5);

        // Press Q position again — should be back to base layer
        let out = engine.process_press(1);
        assert_eq!(out, vec![EngineOutput::KeyDown(W)]);
        assert_eq!(engine.active_layer_name(), "Base");
    }

    #[test]
    fn test_transparent_falls_through() {
        let mut engine = two_layer_keymap();
        engine.process_press(5); // Activate lower layer

        // Position 3 is Transparent on lower layer — should fall through to R on base
        let out = engine.process_press(3);
        assert_eq!(out, vec![EngineOutput::KeyDown(R)]);
    }

    #[test]
    fn test_release_routes_to_original_binding() {
        let mut engine = two_layer_keymap();
        engine.process_press(5); // Activate lower layer
        engine.process_press(0); // Press Num1 (on lower)
        engine.process_release(5); // Release MO — deactivate lower

        // Release position 0 — should release Num1, NOT Q
        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::KeyUp(Num1)]);
    }

    #[test]
    fn test_toggle_layer() {
        let base = Layer {
            name: "Base".into(),
            bindings: vec![
                Binding::KeyPress(A),
                Binding::ToggleLayer(1),
            ],
        };
        let upper = Layer {
            name: "Upper".into(),
            bindings: vec![
                Binding::KeyPress(Num1),
                Binding::ToggleLayer(1),
            ],
        };
        let mut engine = KeymapEngine::new(vec![base, upper], 2);

        // Toggle on
        engine.process_press(1);
        engine.process_release(1);
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(Num1)]);
        engine.process_release(0);

        // Toggle off
        engine.process_press(1);
        engine.process_release(1);
        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::KeyDown(A)]);
    }

    #[test]
    fn test_modifier_press_and_release() {
        let base = Layer {
            name: "Base".into(),
            bindings: vec![
                Binding::ModifierPress(LeftShift),
                Binding::KeyPress(A),
            ],
        };
        let mut engine = KeymapEngine::new(vec![base], 2);

        let out = engine.process_press(0);
        assert_eq!(out, vec![EngineOutput::ModifierDown(LeftShift)]);

        let out = engine.process_release(0);
        assert_eq!(out, vec![EngineOutput::ModifierUp(LeftShift)]);
    }
}
```

**Step 3: Update src-tauri/src/engine/mod.rs**

```rust
pub mod keycodes;
pub mod keymap;
```

**Step 4: Run the tests**

```bash
cd src-tauri && cargo test
```

Expected: All 8 tests pass.

**Step 5: Commit**

```bash
git add -A
git commit -m "feat: keymap engine with key press, layers, and modifiers (TDD)"
```

---

### Task 6: HID Report Builder (TDD)

**Files:**
- Create: `src-tauri/src/engine/hid_report.rs`
- Modify: `src-tauri/src/engine/mod.rs`

**Step 1: Create src-tauri/src/engine/hid_report.rs**

```rust
use super::keycodes::{KeyCode, Modifier};
use super::keymap::EngineOutput;

/// Standard 6KRO HID keyboard report.
/// Byte 0: modifier bitmask
/// Byte 1: reserved (0x00)
/// Bytes 2-7: up to 6 simultaneous keycodes
#[derive(Debug, Clone, PartialEq)]
pub struct HidReport {
    pub modifiers: u8,
    pub keycodes: [u8; 6],
}

impl HidReport {
    pub fn empty() -> Self {
        Self {
            modifiers: 0,
            keycodes: [0; 6],
        }
    }
}

/// Tracks pressed keys and builds HID reports.
pub struct HidReportBuilder {
    pressed_keys: Vec<KeyCode>,
    pressed_modifiers: u8,
}

impl HidReportBuilder {
    pub fn new() -> Self {
        Self {
            pressed_keys: Vec::new(),
            pressed_modifiers: 0,
        }
    }

    /// Apply engine outputs and return the new HID report.
    pub fn apply(&mut self, outputs: &[EngineOutput]) -> HidReport {
        for output in outputs {
            match output {
                EngineOutput::KeyDown(kc) => {
                    if !self.pressed_keys.contains(kc) {
                        self.pressed_keys.push(*kc);
                    }
                }
                EngineOutput::KeyUp(kc) => {
                    self.pressed_keys.retain(|k| k != kc);
                }
                EngineOutput::ModifierDown(m) => {
                    self.pressed_modifiers |= *m as u8;
                }
                EngineOutput::ModifierUp(m) => {
                    self.pressed_modifiers &= !(*m as u8);
                }
            }
        }
        self.build_report()
    }

    fn build_report(&self) -> HidReport {
        let mut report = HidReport {
            modifiers: self.pressed_modifiers,
            keycodes: [0; 6],
        };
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
        let keys = [A, B, C, D, E, F, G]; // 7 keys
        for k in &keys {
            builder.apply(&[EngineOutput::KeyDown(*k)]);
        }
        let report = builder.apply(&[]);
        // Only first 6 should appear
        assert_eq!(report.keycodes[0], A as u8);
        assert_eq!(report.keycodes[5], F as u8);
    }
}
```

**Step 2: Update src-tauri/src/engine/mod.rs**

```rust
pub mod keycodes;
pub mod keymap;
pub mod hid_report;
```

**Step 3: Run the tests**

```bash
cd src-tauri && cargo test
```

Expected: All tests pass (8 from keymap + 7 from hid_report = 15 total).

**Step 4: Commit**

```bash
git add -A
git commit -m "feat: HID report builder with 6KRO support (TDD)"
```

---

### Task 7: Mock Peripheral Adapter

**Files:**
- Modify: `src-tauri/src/pal/mock.rs`

**Step 1: Implement the mock adapter**

The mock adapter simulates a 42-key split keyboard (Corne layout) by sending key events at configurable intervals. It can be triggered from the frontend via Tauri commands.

```rust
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
```

**Step 2: Run tests**

```bash
cd src-tauri && cargo test
```

Expected: All 15 existing tests still pass. No new tests needed — the mock adapter is a test utility.

**Step 3: Commit**

```bash
git add -A
git commit -m "feat: mock peripheral adapter for development without hardware"
```

---

### Task 8: HID Output — Linux uinput

**Files:**
- Create: `src-tauri/src/hid/linux.rs`
- Modify: `src-tauri/src/hid/mod.rs`

**Step 1: Create src-tauri/src/hid/linux.rs**

```rust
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
```

**Step 2: Update src-tauri/src/hid/mod.rs**

```rust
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
```

**Step 3: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: Compiles. (Can't unit-test uinput without root/permissions, so we test via integration in Task 11.)

**Step 4: Commit**

```bash
git add -A
git commit -m "feat: Linux uinput HID output via evdev"
```

---

### Task 9: Tauri IPC — Wire the Full Pipeline

**Files:**
- Create: `src-tauri/src/engine/processor.rs`
- Modify: `src-tauri/src/engine/mod.rs`
- Modify: `src-tauri/src/lib.rs`

This task connects all the pieces: PAL → KeymapEngine → HidReportBuilder → UinputOutput, with Tauri events streaming to the frontend.

**Step 1: Create src-tauri/src/engine/processor.rs**

The processor owns the engine pipeline and runs it in a tokio task:

```rust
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
```

**Step 2: Update src-tauri/src/engine/mod.rs**

```rust
pub mod keycodes;
pub mod keymap;
pub mod hid_report;
pub mod processor;
```

**Step 3: Rewrite src-tauri/src/lib.rs to wire everything together**

```rust
mod pal;
mod engine;
mod hid;

use std::sync::Mutex;
use tauri::Manager;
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

            tokio::spawn(async move {
                engine::processor::run_engine_loop(app_handle, rx, hid_enabled).await;
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tangent");
}
```

**Step 4: Update capabilities to allow the new commands**

Update `src-tauri/capabilities/default.json`:

```json
{
  "identifier": "default",
  "description": "Default capability for Tangent",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:event:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "core:window:allow-close",
    "core:window:allow-minimize",
    "core:window:allow-maximize",
    "core:window:allow-toggle-maximize",
    "core:window:allow-unminimize",
    "core:window:allow-set-always-on-top",
    "core:window:allow-start-dragging",
    "core:window:allow-is-maximized",
    "core:window:allow-set-size",
    "core:window:allow-set-position"
  ]
}
```

**Step 5: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: Compiles with no errors.

**Step 6: Run existing tests (should still pass)**

```bash
cd src-tauri && cargo test
```

Expected: All 15 tests pass.

**Step 7: Commit**

```bash
git add -A
git commit -m "feat: wire PAL → engine → HID pipeline with Tauri IPC"
```

---

### Task 10: Basic Status UI

**Files:**
- Modify: `src/App.tsx`
- Create: `src/components/status-panel.tsx`
- Create: `src/components/key-log.tsx`

**Step 1: Add a shadcn Button component**

```bash
pnpm dlx shadcn@latest add button
```

**Step 2: Create src/components/status-panel.tsx**

```tsx
import { useEngineStore } from '@/stores/engine-store'
import { invoke } from '@tauri-apps/api/core'
import { Button } from '@/components/ui/button'

export function StatusPanel() {
  const status = useEngineStore((s) => s.status)
  const activeLayer = useEngineStore((s) => s.activeLayer)

  const handleStart = async () => {
    await invoke('start_mock')
  }

  const handleStop = async () => {
    await invoke('stop_mock')
  }

  const handleTestKey = async (half: string, position: number) => {
    await invoke('send_mock_key', { half, position, pressed: true })
    setTimeout(async () => {
      await invoke('send_mock_key', { half, position, pressed: false })
    }, 100)
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <div className={`w-2 h-2 rounded-full ${
          status === 'connected' ? 'bg-green-500' :
          status === 'scanning' ? 'bg-yellow-500' :
          'bg-red-500'
        }`} />
        <span className="text-sm text-zinc-400">
          {status === 'connected' ? 'Connected' :
           status === 'scanning' ? 'Scanning...' :
           'Disconnected'}
        </span>
        <span className="text-sm text-zinc-500">
          Layer: <span className="text-zinc-300">{activeLayer}</span>
        </span>
      </div>

      <div className="flex gap-2">
        <Button size="sm" variant="outline" onClick={handleStart}>
          Start Mock
        </Button>
        <Button size="sm" variant="outline" onClick={handleStop}>
          Stop Mock
        </Button>
      </div>

      <div className="flex flex-wrap gap-1">
        {['Q', 'W', 'E', 'R', 'T', 'MO'].map((label, i) => (
          <Button
            key={i}
            size="sm"
            variant="secondary"
            className="w-12 h-10 text-xs"
            onMouseDown={() => invoke('send_mock_key', { half: 'left', position: i, pressed: true })}
            onMouseUp={() => invoke('send_mock_key', { half: 'left', position: i, pressed: false })}
          >
            {label}
          </Button>
        ))}
        <span className="w-2" />
        {['Y', 'U', 'I', 'O', 'P', 'BS'].map((label, i) => (
          <Button
            key={i + 6}
            size="sm"
            variant="secondary"
            className="w-12 h-10 text-xs"
            onMouseDown={() => invoke('send_mock_key', { half: 'right', position: i, pressed: true })}
            onMouseUp={() => invoke('send_mock_key', { half: 'right', position: i, pressed: false })}
          >
            {label}
          </Button>
        ))}
      </div>
    </div>
  )
}
```

**Step 3: Create src/components/key-log.tsx**

```tsx
import { useEngineStore } from '@/stores/engine-store'

export function KeyLog() {
  const recentKeys = useEngineStore((s) => s.recentKeys)

  return (
    <div className="font-mono text-xs space-y-0.5 max-h-64 overflow-y-auto">
      {recentKeys.length === 0 && (
        <p className="text-zinc-600">No key events yet. Start the mock adapter and press some keys.</p>
      )}
      {recentKeys.map((event, i) => (
        <div key={i} className={`${event.state === 'pressed' ? 'text-green-400' : 'text-zinc-500'}`}>
          {event.state === 'pressed' ? '▼' : '▲'} {event.half}[{event.position}]
        </div>
      ))}
    </div>
  )
}
```

**Step 4: Update src/App.tsx**

```tsx
import { useTauriEvents } from '@/hooks/use-tauri-events'
import { StatusPanel } from '@/components/status-panel'
import { KeyLog } from '@/components/key-log'

function App() {
  useTauriEvents()

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100 p-6">
      <h1 className="text-xl font-bold tracking-tight mb-1">Tangent</h1>
      <p className="text-zinc-500 text-sm mb-6">Software keyboard central</p>

      <div className="grid grid-cols-2 gap-6">
        <div>
          <h2 className="text-sm font-medium text-zinc-400 mb-3">Controls</h2>
          <StatusPanel />
        </div>
        <div>
          <h2 className="text-sm font-medium text-zinc-400 mb-3">Key Events</h2>
          <KeyLog />
        </div>
      </div>
    </div>
  )
}

export default App
```

**Step 5: Verify the full app**

```bash
pnpm tauri dev
```

Expected:
1. Window opens with dark UI
2. Click "Start Mock" → status changes to "Connected"
3. Click the virtual keys (Q, W, E, etc.) → key events appear in the log
4. Hold "MO" then click Q → shows the Lower layer is active, events still log
5. Release "MO" → back to Base layer

**Step 6: Commit**

```bash
git add -A
git commit -m "feat: basic status UI with mock keyboard controls and key event log"
```

---

### Task 11: Integration Verification

**Files:**
- No new files — this task verifies the full pipeline.

**Step 1: Run all Rust tests**

```bash
cd src-tauri && cargo test
```

Expected: All 15 tests pass.

**Step 2: Run the app and test the full pipeline**

```bash
pnpm tauri dev
```

Manual verification checklist:
- [ ] App opens with dark theme
- [ ] "Disconnected" status shown on launch
- [ ] Click "Start Mock" → "Connected" with green indicator
- [ ] Click virtual keys → events appear in log
- [ ] "MO" key switches to Lower layer (layer name updates)
- [ ] Release "MO" → back to Base
- [ ] Click "Stop Mock" → "Disconnected"
- [ ] No console errors

**Step 3: Test with HID output (optional — requires uinput permissions)**

```bash
TANGENT_HID=1 pnpm tauri dev
```

If uinput permissions are available, pressing virtual keys should actually type into other applications. If not, the app will log a warning and continue without HID output.

**Step 4: Final commit**

```bash
git add -A
git commit -m "chore: Phase 1 complete — software central MVP with mock adapter"
```

---

## Summary

After completing all 11 tasks, you will have:

1. **Tauri v2 desktop app** with Rust backend and React frontend
2. **Tailwind CSS + shadcn/ui** styled dark-theme UI
3. **Zustand store** with Tauri event bridge for real-time state
4. **Peripheral Abstraction Layer** with types, traits, and a mock adapter
5. **Keymap engine** with key press, modifiers, layers (momentary + toggle), transparent bindings — all test-driven (15 unit tests)
6. **HID report builder** producing standard 6KRO reports
7. **Linux uinput output** for actual keystroke injection
8. **Full pipeline** wired together: PAL → Engine → HID → UI
9. **Interactive test UI** with virtual keyboard buttons and live event log

**What's NOT in this plan (next plans):**
- Real BLE connection (btleplug adapter for ZMK peripherals)
- Visual keyboard SVG rendering
- Profile save/load (JSON files)
- System tray mode
- Hold-tap and combo behaviors
- Overlay window mode
