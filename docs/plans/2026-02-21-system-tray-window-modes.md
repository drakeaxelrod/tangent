# System Tray & Window Modes Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add system tray, overlay window, and window mode transitions so Tangent runs as a proper desktop app with tray → overlay → editor mode switching.

**Architecture:** The Tauri backend manages the system tray icon, intercepts window close events (hide instead of quit), creates an overlay window (always-on-top, transparent, no decorations), and registers a global hotkey (Ctrl+Shift+T) to toggle the overlay. The frontend uses the Tauri window label to decide which React root to render — `<App />` for the main editor or `<OverlayApp />` for the floating keyboard visualization.

**Tech Stack:** Tauri v2 (tray-icon, WebviewWindowBuilder, on_window_event), tauri-plugin-global-shortcut, React 19, Zustand, Tailwind CSS v4

---

## Current State

- **Single window** (`main`) at 1000x700, no native decorations, custom title bar
- **No system tray** — `tray-icon` feature is in Cargo.toml but not wired up
- **No global shortcuts** — `tauri-plugin-global-shortcut` not added yet
- **Single React entry point** — `main.tsx` renders `<App />` unconditionally
- **Existing icons** at `src-tauri/icons/` (32x32.png, icon.png, etc.)
- **Capabilities** in `src-tauri/capabilities/default.json` — only covers `main` window

## Design Reference

From the design doc (`docs/plans/2026-02-21-tangent-software-central-design.md`):

```
Tray (engine running, no window)
  ├── Hotkey → Overlay
  │             ├── Click key / gear → Editor
  │             │                       └── Close → Overlay
  │             └── Hotkey → Tray
  └── Right-click "Open Editor" → Editor
                                    └── Close → Tray
```

**Tray Mode:** No window visible. Tray icon shows connection status. Right-click menu: quick layer switch, battery status, open Overlay, open Editor.

**Overlay Mode:** Minimal, floating, always-on-top window showing keyboard SVG with live key press highlighting. Adjustable opacity. Shows active layer.

**Editor Mode:** Full configuration window (the existing `<App />`).

---

### Task 1: Add Dependencies & Capabilities

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-tauri/capabilities/default.json`

**Step 1: Add global-shortcut plugin to Cargo.toml**

In `src-tauri/Cargo.toml`, add the global-shortcut plugin dependency and the `image-png` feature to tauri:

```toml
[dependencies]
tauri = { version = "2", features = ["tray-icon", "devtools", "image-png"] }
tauri-plugin-global-shortcut = "2"
```

The `image-png` feature allows `Image::from_bytes()` to decode PNG icons for the tray.

**Step 2: Add overlay window to tauri.conf.json**

In `src-tauri/tauri.conf.json`, add the overlay window definition alongside the existing main window. Also add the global-shortcut plugin:

```json
{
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
  },
  "plugins": {
    "global-shortcut": {}
  }
}
```

Note: The overlay window is NOT defined in config — it will be created programmatically via `WebviewWindowBuilder` so we can control when it appears.

**Step 3: Update capabilities**

Replace `src-tauri/capabilities/default.json` with permissions that cover both windows and the global-shortcut plugin:

```json
{
  "identifier": "default",
  "description": "Default capability for Tangent",
  "windows": ["main", "overlay"],
  "permissions": [
    "core:default",
    "core:event:default",
    "core:event:allow-listen",
    "core:event:allow-emit",
    "core:window:default",
    "core:window:allow-close",
    "core:window:allow-minimize",
    "core:window:allow-maximize",
    "core:window:allow-toggle-maximize",
    "core:window:allow-unminimize",
    "core:window:allow-set-always-on-top",
    "core:window:allow-start-dragging",
    "core:window:allow-is-maximized",
    "core:window:allow-set-size",
    "core:window:allow-set-position",
    "core:window:allow-scale-factor",
    "core:window:allow-show",
    "core:window:allow-hide",
    "core:window:allow-set-focus",
    "core:webview:allow-set-webview-zoom",
    "global-shortcut:allow-register",
    "global-shortcut:allow-unregister",
    "global-shortcut:allow-is-registered"
  ]
}
```

Key additions: `core:window:allow-show`, `core:window:allow-hide`, `core:window:allow-set-focus` (needed for window toggling from frontend), all `global-shortcut:*` permissions, and `"overlay"` in the windows list.

**Step 4: Verify dependencies resolve**

Run: `cd src-tauri && cargo check 2>&1 | tail -20`

Expected: Compiles successfully (new plugin downloaded, features enabled).

**Step 5: Commit**

```bash
git add src-tauri/Cargo.toml src-tauri/tauri.conf.json src-tauri/capabilities/default.json
git commit -m "feat: add global-shortcut plugin and overlay window capabilities"
```

---

### Task 2: System Tray with Menu

**Files:**
- Modify: `src-tauri/src/lib.rs`

**Context:** The tray icon is created in the `.setup()` closure of `tauri::Builder`. It uses the existing `32x32.png` icon. The menu has three items: "Show Editor", "Show Overlay", and "Quit". Left-clicking the tray icon shows/focuses the main editor window.

**Step 1: Add tray imports**

At the top of `src-tauri/src/lib.rs`, add these imports (alongside the existing ones):

```rust
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::Manager;
```

**Step 2: Create the tray icon in setup**

Inside the existing `.setup(move |app| { ... })` closure in `lib.rs`, BEFORE the engine loop spawn, add the tray icon setup:

```rust
// --- System tray ---
let show_editor = MenuItem::with_id(app, "show_editor", "Show Editor", true, None::<&str>)?;
let show_overlay = MenuItem::with_id(app, "show_overlay", "Show Overlay", true, None::<&str>)?;
let quit = MenuItem::with_id(app, "quit", "Quit Tangent", true, None::<&str>)?;
let menu = Menu::with_items(app, &[&show_editor, &show_overlay, &quit])?;

let _tray = TrayIconBuilder::new()
    .icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?)
    .tooltip("Tangent — Disconnected")
    .menu(&menu)
    .show_menu_on_left_click(false)
    .on_menu_event(|app, event| match event.id.as_ref() {
        "show_editor" => {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }
        "show_overlay" => {
            // Overlay creation handled in Task 4
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let app = tray.app_handle();
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }
    })
    .build(app)?;
```

**Step 3: Verify it compiles**

Run: `cd src-tauri && cargo check 2>&1 | tail -20`

Expected: Compiles successfully. When the app runs, a tray icon appears.

**Step 4: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat: add system tray with menu (show editor, show overlay, quit)"
```

---

### Task 3: Hide to Tray on Close

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Modify: `src/components/title-bar.tsx`

**Context:** When the user closes the main editor window (via title bar X button or Alt+F4), the window should hide instead of quitting. The app keeps running in the tray. "Quit" in the tray menu is the only way to fully exit. The overlay window should close normally (destroy) when closed.

**Step 1: Add on_window_event to Builder**

In `lib.rs`, add `.on_window_event()` to the `tauri::Builder` chain, BEFORE `.setup()`:

```rust
.on_window_event(|window, event| {
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        // Main editor window: hide to tray instead of quitting
        if window.label() == "main" {
            api.prevent_close();
            let _ = window.hide();
        }
        // Overlay and other windows: close normally
    }
})
```

**Step 2: Update title bar close button**

In `src/components/title-bar.tsx`, the close button currently calls `appWindow.close()`. This will now trigger `CloseRequested` which the backend intercepts to hide. No change needed — it already does the right thing. But we should also add a way to actually quit from the UI if desired. For now, the tray "Quit" menu item handles this. No frontend change needed.

**Step 3: Verify it compiles**

Run: `cd src-tauri && cargo check 2>&1 | tail -20`

Expected: Compiles. When running, clicking X hides the window; tray icon remains. Left-clicking tray icon brings it back.

**Step 4: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat: hide main window to tray on close instead of quitting"
```

---

### Task 4: Overlay Window Creation

**Files:**
- Modify: `src-tauri/src/lib.rs`

**Context:** The overlay is a separate Tauri webview window that loads the same `index.html` frontend. It's created programmatically when the user clicks "Show Overlay" in the tray menu or presses the global hotkey. The window is: always-on-top, no decorations, transparent background, skip taskbar, small size (600x250). If it already exists, toggling shows/hides it.

**Step 1: Add a helper function to create or toggle the overlay**

Add this function in `lib.rs`, above the `run()` function:

```rust
use tauri::WebviewUrl;

fn toggle_overlay(app: &tauri::AppHandle) {
    if let Some(overlay) = app.get_webview_window("overlay") {
        // Already exists — toggle visibility
        if overlay.is_visible().unwrap_or(false) {
            let _ = overlay.hide();
        } else {
            let _ = overlay.show();
            let _ = overlay.set_focus();
        }
    } else {
        // Create the overlay window
        let builder = tauri::WebviewWindowBuilder::new(
            app,
            "overlay",
            WebviewUrl::App("index.html".into()),
        )
        .title("Tangent Overlay")
        .inner_size(650.0, 260.0)
        .always_on_top(true)
        .transparent(true)
        .decorations(false)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false);

        match builder.build() {
            Ok(_) => log::info!("Overlay window created"),
            Err(e) => log::error!("Failed to create overlay window: {}", e),
        }
    }
}
```

**Step 2: Wire up tray menu "Show Overlay"**

In the tray `on_menu_event` handler (from Task 2), replace the placeholder:

```rust
"show_overlay" => {
    toggle_overlay(app);
}
```

**Step 3: Add a Tauri command for frontend overlay toggle**

This lets the overlay's gear button open the editor and vice versa:

```rust
#[tauri::command]
fn toggle_overlay_window(app: tauri::AppHandle) {
    toggle_overlay(&app);
}

#[tauri::command]
fn show_editor_window(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
```

Add both commands to the `invoke_handler`:

```rust
.invoke_handler(tauri::generate_handler![
    // ... existing commands ...
    toggle_overlay_window,
    show_editor_window,
])
```

**Step 4: Verify it compiles**

Run: `cd src-tauri && cargo check 2>&1 | tail -20`

Expected: Compiles. "Show Overlay" in tray menu creates a floating window.

**Step 5: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat: add overlay window creation and toggle commands"
```

---

### Task 5: Global Hotkey (Ctrl+Shift+T)

**Files:**
- Modify: `src-tauri/src/lib.rs`

**Context:** Register a global shortcut (Ctrl+Shift+T) that toggles the overlay window visibility. Uses `tauri-plugin-global-shortcut` which was added as a dependency in Task 1.

**Step 1: Add the plugin to the Builder**

In `lib.rs`, add the import:

```rust
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};
```

Add the plugin to the `tauri::Builder` chain, BEFORE `.setup()`:

```rust
.plugin(
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                let overlay_shortcut = Shortcut::new(
                    Some(Modifiers::CONTROL | Modifiers::SHIFT),
                    Code::KeyT,
                );
                if shortcut == &overlay_shortcut {
                    toggle_overlay(app);
                }
            }
        })
        .build(),
)
```

**Step 2: Register the shortcut in setup**

Inside `.setup()`, after the tray setup:

```rust
// --- Global shortcut ---
let shortcut = Shortcut::new(
    Some(Modifiers::CONTROL | Modifiers::SHIFT),
    Code::KeyT,
);
app.global_shortcut().register(shortcut)?;
log::info!("Registered global shortcut: Ctrl+Shift+T");
```

**Step 3: Verify it compiles**

Run: `cd src-tauri && cargo check 2>&1 | tail -20`

Expected: Compiles. Ctrl+Shift+T toggles the overlay from anywhere.

**Step 4: Commit**

```bash
git add src-tauri/src/lib.rs
git commit -m "feat: register Ctrl+Shift+T global hotkey to toggle overlay"
```

---

### Task 6: Frontend Multi-Window Routing

**Files:**
- Modify: `src/main.tsx`

**Context:** Both the main editor and overlay windows load the same `index.html` (which bootstraps `main.tsx`). We use `getCurrentWindow().label` from `@tauri-apps/api/window` to determine which React component tree to render. The main window (label `"main"`) renders `<App />`. The overlay window (label `"overlay"`) renders `<OverlayApp />` (created in Task 7).

**Step 1: Update main.tsx**

Replace the contents of `src/main.tsx`:

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './index.css'
import App from './App.tsx'
import { OverlayApp } from './OverlayApp.tsx'

const windowLabel = getCurrentWindow().label

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    {windowLabel === 'overlay' ? <OverlayApp /> : <App />}
  </StrictMode>,
)
```

**Step 2: Verify TypeScript compiles (after Task 7 creates OverlayApp)**

This task and Task 7 must be done together. The TypeScript check happens after Task 7.

**Step 3: Commit (combined with Task 7)**

Will be committed together with OverlayApp.

---

### Task 7: Overlay React Component

**Files:**
- Create: `src/OverlayApp.tsx`

**Context:** The overlay is a minimal, floating keyboard visualization. It shows the keyboard SVG with live key press highlighting, the active layer name, and a gear button to open the editor. The background is transparent (the window itself is transparent). It reuses the `KeyboardLayout` component and listens to the same Tauri events as the main app.

The overlay needs to:
1. Listen to `key-event` from the engine to highlight pressed keys
2. Listen to `active-layer` to show the current layer
3. Fetch keymap data (physical layouts, layers, behaviors) from the ZMK Studio commands if a device is connected
4. Have a drag region so the user can move it
5. Have a gear button that shows the editor window

**Step 1: Create OverlayApp.tsx**

Create `src/OverlayApp.tsx`:

```tsx
import { useState, useEffect, useMemo, useCallback } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Settings } from 'lucide-react'
import { KeyboardLayout } from '@/components/keyboard-layout'
import type {
  LayoutPayload,
  LayerPayload,
  BehaviorPayload,
  KeyAttrsPayload,
  BindingPayload,
} from '@/stores/studio-store'

interface KeymapPayload {
  layers: LayerPayload[]
  available_layers: number
  max_layer_name_length: number
}

interface PhysicalLayoutsPayload {
  active_layout_index: number
  layouts: LayoutPayload[]
}

export function OverlayApp() {
  const [activeLayer, setActiveLayer] = useState(0)
  const [layers, setLayers] = useState<LayerPayload[]>([])
  const [physicalLayouts, setPhysicalLayouts] = useState<LayoutPayload[]>([])
  const [activeLayoutIndex, setActiveLayoutIndex] = useState(0)
  const [behaviors, setBehaviors] = useState<BehaviorPayload[]>([])
  const [pressedPositions, setPressedPositions] = useState<Set<number>>(new Set())

  // Fetch device data
  const loadData = useCallback(async () => {
    try {
      const layouts = await invoke<PhysicalLayoutsPayload>('studio_get_physical_layouts')
      setPhysicalLayouts(layouts.layouts)
      setActiveLayoutIndex(layouts.active_layout_index)
    } catch { /* device may not be connected */ }

    try {
      const behaviorList = await invoke<BehaviorPayload[]>('studio_list_behaviors')
      setBehaviors(behaviorList)
    } catch { /* ignore */ }

    try {
      const keymap = await invoke<KeymapPayload>('studio_get_keymap')
      setLayers(keymap.layers)
    } catch { /* ignore */ }
  }, [])

  useEffect(() => {
    loadData()
  }, [loadData])

  // Listen for active layer changes from the engine
  useEffect(() => {
    const unlisten = listen<number>('active-layer', (event) => {
      setActiveLayer(event.payload)
    })
    return () => { unlisten.then((fn) => fn()) }
  }, [])

  // Listen for key events to highlight pressed keys
  useEffect(() => {
    const unlisten = listen<{ half: string; position: number; state: string }>(
      'key-event',
      (event) => {
        const { position, state } = event.payload
        setPressedPositions((prev) => {
          const next = new Set(prev)
          if (state === 'pressed') {
            next.add(position)
          } else {
            next.delete(position)
          }
          return next
        })
      },
    )
    return () => { unlisten.then((fn) => fn()) }
  }, [])

  // Listen for studio data changes (lock state, unsaved changes)
  useEffect(() => {
    const unlisten = listen<string>('studio:lock-state-changed', (event) => {
      if (event.payload === 'unlocked') {
        loadData()
      }
    })
    return () => { unlisten.then((fn) => fn()) }
  }, [loadData])

  const behaviorMap = useMemo(
    () => new Map(behaviors.map((b) => [b.id, b.display_name])),
    [behaviors],
  )

  const layout = physicalLayouts[activeLayoutIndex]
  const currentLayer = layers[activeLayer] ?? layers[0]

  const handleOpenEditor = async () => {
    await invoke('show_editor_window')
  }

  return (
    <div className="h-screen flex flex-col bg-transparent">
      {/* Drag region */}
      <div
        data-tauri-drag-region
        className="h-6 flex items-center justify-between px-3 select-none"
      >
        <span
          data-tauri-drag-region
          className="text-[10px] font-medium text-slate-500/70"
        >
          {currentLayer?.name || `Layer ${activeLayer}`}
        </span>
        <button
          onClick={handleOpenEditor}
          className="text-slate-500/70 hover:text-slate-300 transition-colors"
        >
          <Settings className="w-3 h-3" />
        </button>
      </div>

      {/* Keyboard visualization */}
      <div className="flex-1 px-2 pb-2">
        {layout && currentLayer ? (
          <KeyboardLayout
            keys={layout.keys}
            bindings={currentLayer.bindings}
            behaviorMap={behaviorMap}
            pressedPositions={pressedPositions}
          />
        ) : (
          <div className="h-full flex items-center justify-center">
            <p className="text-xs text-slate-600">No keyboard connected</p>
          </div>
        )}
      </div>
    </div>
  )
}
```

**Step 2: Add `pressedPositions` prop to KeyboardLayout**

Modify `src/components/keyboard-layout.tsx` to accept an optional `pressedPositions` prop for highlighting pressed keys:

Update the `KeyboardLayoutProps` interface:

```typescript
interface KeyboardLayoutProps {
  keys: KeyAttrsPayload[]
  bindings: BindingPayload[]
  behaviorMap: Map<number, string>
  pressedPositions?: Set<number>
}
```

Update the component signature:

```typescript
export function KeyboardLayout({ keys, bindings, behaviorMap, pressedPositions }: KeyboardLayoutProps) {
```

In the key rendering, add a highlight effect when a key is pressed. Inside the `keys.map()`, after computing `style`:

```typescript
const isPressed = pressedPositions?.has(idx) ?? false
```

Then on the key `<div>`, add a conditional ring/glow class:

```typescript
className={`absolute flex flex-col items-center justify-center rounded-[5px] border ${style.bg} ${style.border} ${
  isPressed ? 'ring-1 ring-indigo-400/80 brightness-125' : ''
} transition-all duration-75`}
```

**Step 3: Verify TypeScript compiles**

Run: `pnpm tsc -b --noEmit`

Expected: No errors.

**Step 4: Commit**

```bash
git add src/main.tsx src/OverlayApp.tsx src/components/keyboard-layout.tsx
git commit -m "feat: add overlay window with live keyboard visualization"
```

---

### Task 8: Transparent Overlay Styling

**Files:**
- Modify: `src/index.css`

**Context:** The overlay window has `transparent: true` in its Tauri config. For transparency to work, the webview's `<html>` and `<body>` must have a transparent background. We need to ensure our CSS doesn't set an opaque background on the root elements when running in the overlay. The main editor should keep its dark background.

**Step 1: Update index.css**

The current `index.css` sets `background: #020617` on the `body`. This is fine for the main editor but would block transparency for the overlay. Since the overlay's `<OverlayApp />` already sets `bg-transparent` on its root div, we need the body to be transparent when in the overlay window.

The cleanest approach: remove the body background from CSS and let each React root component set its own background. In `src/index.css`, change:

```css
body {
  background: #020617;
}
```

to:

```css
body {
  background: transparent;
}
```

Then in `src/App.tsx`, the root `<div>` already has `className="h-screen flex flex-col bg-slate-950 text-slate-100"` which provides the dark background for the editor. The overlay's root div has `bg-transparent`. This works.

**Step 2: Verify visually**

Run: `just dev` (or `pnpm tauri dev`)

Expected: Main editor still has dark background. Clicking "Show Overlay" in tray creates a floating transparent window with keyboard layout.

**Step 3: Commit**

```bash
git add src/index.css
git commit -m "feat: make body background transparent for overlay window support"
```

---

### Task 9: Build Verification

**Files:** None (verification only)

**Step 1: TypeScript check**

Run: `pnpm tsc -b --noEmit`

Expected: No errors.

**Step 2: Rust check**

Run: `cd src-tauri && cargo check 2>&1 | tail -30`

Expected: Compiles without errors.

**Step 3: Full dev build**

Run: `pnpm tauri dev`

Expected: App launches with:
- System tray icon visible
- Right-click tray → "Show Editor", "Show Overlay", "Quit Tangent"
- Left-click tray → shows/focuses editor window
- Clicking X on editor → hides to tray (doesn't quit)
- "Show Overlay" → floating transparent keyboard window appears
- Ctrl+Shift+T → toggles overlay visibility
- Gear button on overlay → shows editor
- "Quit Tangent" → app fully exits

---

## File Change Summary

| File | Action | Description |
|------|--------|-------------|
| `src-tauri/Cargo.toml` | Modify | Add `image-png` feature, `tauri-plugin-global-shortcut` |
| `src-tauri/tauri.conf.json` | Modify | Add `plugins.global-shortcut` config |
| `src-tauri/capabilities/default.json` | Modify | Add overlay window, show/hide/focus, global-shortcut perms |
| `src-tauri/src/lib.rs` | Modify | System tray, hide-on-close, overlay window, global hotkey |
| `src/main.tsx` | Modify | Multi-window routing by window label |
| `src/OverlayApp.tsx` | Create | Overlay React component |
| `src/components/keyboard-layout.tsx` | Modify | Add `pressedPositions` prop for key highlighting |
| `src/index.css` | Modify | Transparent body background |
