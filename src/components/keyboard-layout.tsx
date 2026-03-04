import { useMemo } from 'react'
import type { KeyAttrsPayload, BindingPayload } from '@/stores/studio-store'

// ---------------------------------------------------------------------------
// HID Usage ID → display label
// ---------------------------------------------------------------------------

const HID_LABELS: Record<number, string> = {
  // Letters
  0x04: 'A', 0x05: 'B', 0x06: 'C', 0x07: 'D', 0x08: 'E',
  0x09: 'F', 0x0A: 'G', 0x0B: 'H', 0x0C: 'I', 0x0D: 'J',
  0x0E: 'K', 0x0F: 'L', 0x10: 'M', 0x11: 'N', 0x12: 'O',
  0x13: 'P', 0x14: 'Q', 0x15: 'R', 0x16: 'S', 0x17: 'T',
  0x18: 'U', 0x19: 'V', 0x1A: 'W', 0x1B: 'X', 0x1C: 'Y', 0x1D: 'Z',
  // Numbers
  0x1E: '1', 0x1F: '2', 0x20: '3', 0x21: '4', 0x22: '5',
  0x23: '6', 0x24: '7', 0x25: '8', 0x26: '9', 0x27: '0',
  // Control
  0x28: '↵', 0x29: 'Esc', 0x2A: '⌫', 0x2B: 'Tab', 0x2C: '␣',
  // Symbols
  0x2D: '-', 0x2E: '=', 0x2F: '[', 0x30: ']', 0x31: '\\',
  0x33: ';', 0x34: "'", 0x35: '`', 0x36: ',', 0x37: '.', 0x38: '/',
  // Locks
  0x39: 'Caps',
  // F-keys
  0x3A: 'F1', 0x3B: 'F2', 0x3C: 'F3', 0x3D: 'F4',
  0x3E: 'F5', 0x3F: 'F6', 0x40: 'F7', 0x41: 'F8',
  0x42: 'F9', 0x43: 'F10', 0x44: 'F11', 0x45: 'F12',
  // Navigation
  0x46: 'PrtSc', 0x47: 'ScrLk', 0x48: 'Pause',
  0x49: 'Ins', 0x4A: 'Home', 0x4B: 'PgUp',
  0x4C: 'Del', 0x4D: 'End', 0x4E: 'PgDn',
  0x4F: '→', 0x50: '←', 0x51: '↓', 0x52: '↑',
  // Keypad
  0x53: 'Num', 0x54: '/', 0x55: '*', 0x56: '-',
  0x57: '+', 0x58: '↵', 0x62: '0',
  // Keypad numbers
  0x59: '1', 0x5A: '2', 0x5B: '3', 0x5C: '4', 0x5D: '5',
  0x5E: '6', 0x5F: '7', 0x60: '8', 0x61: '9',
  // Modifiers
  0xE0: 'Ctrl', 0xE1: 'Shift', 0xE2: 'Alt', 0xE3: 'Super',
  0xE4: 'Ctrl', 0xE5: 'Shift', 0xE6: 'AltGr', 0xE7: 'Super',
}

const MOD_BITS: [number, string][] = [
  [0x01, 'Ctrl'], [0x02, 'Shft'], [0x04, 'Alt'], [0x08, 'Gui'],
  [0x10, 'Ctrl'], [0x20, 'Shft'], [0x40, 'Alt'], [0x80, 'Gui'],
]

function paramToKeyLabel(param: number): string {
  if (param === 0) return ''
  // ZMK Studio sends 32-bit params: upper 16 bits = HID usage page, lower 16 = value
  // Keyboard page = 0x0007, e.g. 458976 (0x000700E0) = Left Ctrl
  if ((param >> 16) === 0x0007) param = param & 0xFFFF
  const keyCode = param & 0xFF
  const mods = (param >> 8) & 0xFF

  const modNames = mods
    ? MOD_BITS.filter(([bit]) => mods & bit).map(([, n]) => n)
    : []

  // Modifier bits only, no keycode — show just the modifier name(s)
  if (keyCode === 0 && modNames.length > 0) {
    return modNames.join('+')
  }

  let label = HID_LABELS[keyCode] ?? `${keyCode}`

  if (modNames.length > 0) {
    label = `${modNames.join('+')}+${label}`
  }

  return label
}

// ---------------------------------------------------------------------------
// Behavior-aware label formatting
// ---------------------------------------------------------------------------

type KeyType = 'alpha' | 'mod' | 'layer' | 'transparent' | 'none' | 'special'

interface KeyLabel {
  main: string
  sub?: string
  type: KeyType
}

function formatBehaviorName(name: string): string {
  return name.replace(/_/g, ' ').replace(/\b\w/g, c => c.toUpperCase())
}

function isLikelyHidParam(param: number): boolean {
  if (param === 0) return false
  const page = param >> 16
  return page === 0x0007 || (page === 0 && param <= 0xFFFF)
}

function formatBinding(
  behaviorName: string,
  param1: number,
  param2: number,
): KeyLabel {
  const name = behaviorName.toLowerCase()

  // Transparent
  if (name.includes('transparent')) return { main: '▽', type: 'transparent' }

  // None
  if (name.includes('none') && !name.includes('zone')) return { main: '', type: 'none' }

  // Key Press
  if (name.includes('key press')) {
    const isModifier = (param1 & 0xFF) >= 0xE0
    return { main: paramToKeyLabel(param1), type: isModifier ? 'mod' : 'alpha' }
  }

  // Mod-Tap (also matches custom hold-tap variants like "home_row_mods")
  if ((name.includes('mod') && name.includes('tap')) ||
      (name.includes('home') && name.includes('mod'))) {
    return {
      main: paramToKeyLabel(param2),
      sub: paramToKeyLabel(param1),
      type: 'mod',
    }
  }

  // Layer-Tap
  if (name.includes('layer') && name.includes('tap')) {
    return {
      main: paramToKeyLabel(param2),
      sub: `L${param1}`,
      type: 'layer',
    }
  }

  // Momentary Layer
  if (name.includes('momentary')) return { main: `L${param1}`, type: 'layer' }

  // Toggle Layer
  if (name.includes('toggle')) return { main: `TG ${param1}`, type: 'layer' }

  // Sticky Key
  if (name.includes('sticky') && name.includes('key')) {
    return { main: paramToKeyLabel(param1), sub: 'sticky', type: 'mod' }
  }

  // Sticky Layer
  if (name.includes('sticky') && name.includes('layer')) {
    return { main: `SL${param1}`, type: 'layer' }
  }

  // Bootloader / Reset
  if (name.includes('bootloader')) return { main: 'Boot', type: 'special' }
  if (name.includes('reset')) return { main: 'Reset', type: 'special' }

  // Fallback — smart detection for custom behaviors
  const p1Label = isLikelyHidParam(param1) ? paramToKeyLabel(param1) : ''
  const p2Label = isLikelyHidParam(param2) ? paramToKeyLabel(param2) : ''

  // Two recognizable HID params → hold-tap-like (param1 = hold, param2 = tap)
  if (p1Label && p2Label) {
    return { main: p2Label, sub: p1Label, type: 'mod' }
  }

  // One recognizable HID param → just show the key symbol
  if (p1Label || p2Label) {
    return { main: p1Label || p2Label, type: 'alpha' }
  }

  // Small param1 with no param2 → likely a layer reference
  if (param1 > 0 && param1 < 20 && !param2) {
    return { main: `L${param1}`, sub: formatBehaviorName(behaviorName), type: 'layer' }
  }

  // Truly unknown — show full formatted name, never truncated
  return {
    main: formatBehaviorName(behaviorName),
    sub: undefined,
    type: 'special',
  }
}

// ---------------------------------------------------------------------------
// Styling per key type (CSS variable references for theme support)
// ---------------------------------------------------------------------------

const KEY_STYLES: Record<KeyType, { bg: string; border: string; text: string; sub: string }> = {
  alpha:       { bg: 'var(--key-alpha-bg)',       border: 'var(--key-alpha-border)',       text: 'var(--key-alpha-text)',       sub: 'var(--key-alpha-sub)' },
  mod:         { bg: 'var(--key-mod-bg)',          border: 'var(--key-mod-border)',          text: 'var(--key-mod-text)',          sub: 'var(--key-mod-sub)' },
  layer:       { bg: 'var(--key-layer-bg)',        border: 'var(--key-layer-border)',        text: 'var(--key-layer-text)',        sub: 'var(--key-layer-sub)' },
  transparent: { bg: 'var(--key-transparent-bg)',  border: 'var(--key-transparent-border)',  text: 'var(--key-transparent-text)',  sub: 'var(--key-transparent-sub)' },
  none:        { bg: 'var(--key-none-bg)',         border: 'var(--key-none-border)',         text: 'var(--key-none-text)',         sub: 'var(--key-none-sub)' },
  special:     { bg: 'var(--key-special-bg)',      border: 'var(--key-special-border)',      text: 'var(--key-special-text)',      sub: 'var(--key-special-sub)' },
}

// ---------------------------------------------------------------------------
// Component
// ---------------------------------------------------------------------------

interface KeyboardLayoutProps {
  keys: KeyAttrsPayload[]
  bindings: BindingPayload[]
  behaviorMap: Map<number, string>
  pressedPositions?: Set<number>
}

export function KeyboardLayout({ keys, bindings, behaviorMap, pressedPositions }: KeyboardLayoutProps) {
  const bbox = useMemo(() => {
    let maxX = 0
    let maxY = 0
    for (const k of keys) {
      maxX = Math.max(maxX, k.x + k.width)
      maxY = Math.max(maxY, k.y + k.height)
    }
    return { width: maxX, height: maxY }
  }, [keys])

  const keyLabels = useMemo(() => {
    return keys.map((_, idx) => {
      const binding = bindings[idx]
      if (!binding) return { main: '', type: 'none' as KeyType }
      const behaviorName = behaviorMap.get(binding.behavior_id) ?? ''
      return formatBinding(behaviorName, binding.param1, binding.param2)
    })
  }, [keys, bindings, behaviorMap])

  if (keys.length === 0) return null

  const keyShrink = 0.93

  return (
    <div className="w-full h-full flex items-center justify-center">
      <div
        className="rounded-xl bg-transparent"
        style={{
          aspectRatio: `${bbox.width} / ${bbox.height}`,
          containerType: 'inline-size',
          maxWidth: '100%',
          maxHeight: '100%',
          width: '100%',
        }}
      >
        <div className="relative w-full h-full">
          {keys.map((key, idx) => {
            const label = keyLabels[idx]
            const style = KEY_STYLES[label.type]
            const isPressed = pressedPositions?.has(idx) ?? false

            const rawW = (key.width / bbox.width) * 100
            const rawH = (key.height / bbox.height) * 100
            const widthPct = rawW * keyShrink
            const heightPct = rawH * keyShrink
            const leftPct = (key.x / bbox.width) * 100 + (rawW - widthPct) / 2
            const topPct = (key.y / bbox.height) * 100 + (rawH - heightPct) / 2

            const hasRotation = key.r !== 0
            const originX = hasRotation ? ((key.rx - key.x) / key.width) * 100 : 50
            const originY = hasRotation ? ((key.ry - key.y) / key.height) * 100 : 50

            return (
              <div
                key={idx}
                className="absolute flex flex-col items-center justify-center rounded-[5px] border transition-all duration-75"
                style={{
                  left: `${leftPct}%`,
                  top: `${topPct}%`,
                  width: `${widthPct}%`,
                  height: `${heightPct}%`,
                  backgroundColor: style.bg,
                  borderColor: style.border,
                  transform: hasRotation ? `rotate(${key.r / 100}deg)` : undefined,
                  transformOrigin: hasRotation ? `${originX}% ${originY}%` : undefined,
                  boxShadow: label.type !== 'none'
                    ? `var(--key-shadow)${isPressed ? ', 0 0 0 1px var(--key-pressed-ring)' : ''}`
                    : undefined,
                  filter: isPressed ? 'brightness(1.15)' : undefined,
                }}
              >
                <span
                  className="font-semibold leading-none text-center"
                  style={{ fontSize: 'clamp(8px, 2cqw, 16px)', color: style.text }}
                >
                  {label.main}
                </span>
                {label.sub && (
                  <span
                    className="leading-none text-center mt-0.5"
                    style={{ fontSize: 'clamp(6px, 1.4cqw, 12px)', color: style.sub }}
                  >
                    {label.sub}
                  </span>
                )}
              </div>
            )
          })}
        </div>
      </div>
    </div>
  )
}
