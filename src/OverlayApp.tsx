import { useState, useEffect, useMemo, useCallback } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Settings } from 'lucide-react'
import { KeyboardLayout } from '@/components/keyboard-layout'
import type {
  LayoutPayload,
  LayerPayload,
  BehaviorPayload,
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

  useEffect(() => {
    const unlisten = listen<number>('active-layer', (event) => {
      setActiveLayer(event.payload)
    })
    return () => { unlisten.then((fn) => fn()) }
  }, [])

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
    <div className="h-screen p-2 bg-transparent">
      <div className="h-full rounded-xl bg-surface-overlay backdrop-blur-xl border border-border-default shadow-2xl shadow-black/50 flex flex-col overflow-hidden">
        {/* Header bar */}
        <div
          data-tauri-drag-region
          className="h-7 flex items-center justify-between px-3 border-b border-border-subtle select-none shrink-0"
        >
          <span
            data-tauri-drag-region
            className="text-[10px] font-semibold text-text-secondary tracking-wide"
          >
            {currentLayer?.name || `Layer ${activeLayer}`}
          </span>
          <button
            onClick={handleOpenEditor}
            className="text-text-tertiary hover:text-text-primary transition-colors"
          >
            <Settings className="w-3 h-3" />
          </button>
        </div>

        {/* Keyboard visualization */}
        <div className="flex-1 flex items-center justify-center px-3 py-1 min-h-0">
          {layout && currentLayer ? (
            <KeyboardLayout
              keys={layout.keys}
              bindings={currentLayer.bindings}
              behaviorMap={behaviorMap}
              pressedPositions={pressedPositions}
            />
          ) : (
            <p className="text-[11px] text-text-tertiary">No keyboard connected</p>
          )}
        </div>
      </div>
    </div>
  )
}
