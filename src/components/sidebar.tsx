import { useEffect, useCallback } from 'react'
import { invoke } from '@tauri-apps/api/core'
import {
  Bluetooth,
  BluetoothSearching,
  Loader2,
  Lock,
  Unlock,
  Unplug,
  Save,
  Undo2,
} from 'lucide-react'
import {
  useStudioStore,
  type DiscoveredDevice,
  type LayerPayload,
  type LayoutPayload,
  type BehaviorPayload,
} from '@/stores/studio-store'

interface DeviceSession {
  device_name: string
  lock_state: string
  has_physical_layouts: boolean
}

interface KeymapPayload {
  layers: LayerPayload[]
  available_layers: number
  max_layer_name_length: number
}

interface PhysicalLayoutsPayload {
  active_layout_index: number
  layouts: LayoutPayload[]
}

interface SidebarProps {
  selectedLayerIndex: number
  onSelectLayer: (index: number) => void
}

export function Sidebar({ selectedLayerIndex, onSelectLayer }: SidebarProps) {
  const connectionState = useStudioStore((s) => s.connectionState)
  const scannedDevices = useStudioStore((s) => s.scannedDevices)
  const connectedDeviceName = useStudioStore((s) => s.connectedDeviceName)
  const lockState = useStudioStore((s) => s.lockState)
  const layers = useStudioStore((s) => s.layers)
  const physicalLayouts = useStudioStore((s) => s.physicalLayouts)
  const hasUnsavedChanges = useStudioStore((s) => s.hasUnsavedChanges)
  const error = useStudioStore((s) => s.error)

  const {
    setConnectionState,
    setScannedDevices,
    setConnectedDevice,
    setLockState,
    setKeymap,
    setPhysicalLayouts,
    setBehaviors,
    setUnsavedChanges,
    setError,
    reset,
  } = useStudioStore()

  const loadDeviceData = useCallback(async () => {
    try {
      const layouts = await invoke<PhysicalLayoutsPayload>('studio_get_physical_layouts')
      setPhysicalLayouts(layouts.layouts, layouts.active_layout_index)
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      if (!msg.includes('requires unlock')) setError(msg)
    }

    try {
      const behaviorList = await invoke<BehaviorPayload[]>('studio_list_behaviors')
      setBehaviors(behaviorList)
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      if (!msg.includes('requires unlock')) setError(msg)
    }

    try {
      const keymap = await invoke<KeymapPayload>('studio_get_keymap')
      setKeymap({ layers: keymap.layers, available_layers: keymap.available_layers })
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err)
      if (!msg.includes('requires unlock')) setError(msg)
    }
  }, [setBehaviors, setPhysicalLayouts, setKeymap, setError])

  const needsData = layers.length === 0 || physicalLayouts.length === 0
  useEffect(() => {
    if (connectionState === 'connected' && lockState === 'unlocked' && needsData) {
      loadDeviceData()
    }
  }, [connectionState, lockState, needsData, loadDeviceData])

  const handleScan = async () => {
    setError(null)
    setConnectionState('scanning')
    try {
      const devices = await invoke<DiscoveredDevice[]>('studio_scan')
      setScannedDevices(devices)
      setConnectionState('disconnected')
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
      setConnectionState('disconnected')
    }
  }

  const handleConnect = async (address: string) => {
    setError(null)
    setConnectionState('connecting')
    try {
      const session = await invoke<DeviceSession>('studio_connect', { address })
      setConnectedDevice(session.device_name)
      setLockState(session.lock_state as 'locked' | 'unlocked')
      setConnectionState('connected')
      await loadDeviceData()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
      setConnectionState('disconnected')
    }
  }

  const handleDisconnect = async () => {
    try { await invoke('studio_disconnect') } catch { /* ignore */ }
    reset()
  }

  const handleSave = async () => {
    try {
      await invoke('studio_save_changes')
      setUnsavedChanges(false)
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const handleDiscard = async () => {
    try {
      await invoke('studio_discard_changes')
      setUnsavedChanges(false)
      const keymap = await invoke<KeymapPayload>('studio_get_keymap')
      setKeymap({ layers: keymap.layers, available_layers: keymap.available_layers })
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  const isConnected = connectionState === 'connected'
  const isUnlocked = isConnected && lockState === 'unlocked'

  return (
    <aside className="w-56 flex flex-col bg-surface-raised border-r border-border-default">
      {/* Error toast */}
      {error && (
        <div className="mx-3 mt-3 rounded-md border border-danger/20 bg-danger-soft px-3 py-2 text-[11px] text-danger">
          <p className="line-clamp-2">{error}</p>
          <button
            onClick={() => setError(null)}
            className="mt-1 text-[10px] text-danger/60 hover:text-danger"
          >
            Dismiss
          </button>
        </div>
      )}

      {/* Device section */}
      <div className="px-3 pt-4 pb-3">
        <h3 className="text-[10px] font-semibold text-text-tertiary uppercase tracking-wider mb-2">
          Keyboard
        </h3>

        {/* Disconnected — no devices scanned */}
        {connectionState === 'disconnected' && scannedDevices.length === 0 && (
          <div>
            <p className="text-xs text-text-tertiary mb-3">No device connected</p>
            <button
              onClick={handleScan}
              className="w-full flex items-center justify-center gap-1.5 px-3 py-2 text-xs font-medium rounded-md bg-accent text-text-inverted hover:opacity-90 transition-colors"
            >
              <BluetoothSearching className="w-3.5 h-3.5" />
              Scan
            </button>
          </div>
        )}

        {/* Scanning */}
        {connectionState === 'scanning' && (
          <div className="flex items-center gap-2 text-xs text-text-secondary">
            <Loader2 className="w-3.5 h-3.5 animate-spin text-accent" />
            Scanning...
          </div>
        )}

        {/* Connecting */}
        {connectionState === 'connecting' && (
          <div className="flex items-center gap-2 text-xs text-text-secondary">
            <Loader2 className="w-3.5 h-3.5 animate-spin text-accent" />
            Connecting...
          </div>
        )}

        {/* Scanned devices list */}
        {connectionState === 'disconnected' && scannedDevices.length > 0 && (
          <div className="space-y-1.5">
            {scannedDevices.map((device) => (
              <button
                key={device.address}
                onClick={() => handleConnect(device.address)}
                className="w-full flex items-center gap-2 rounded-md px-2 py-1.5 text-left hover:bg-surface-inset transition-colors group"
              >
                <Bluetooth className="w-3 h-3 text-text-tertiary group-hover:text-accent shrink-0" />
                <div className="min-w-0 flex-1">
                  <p className="text-xs font-medium text-text-primary truncate">
                    {device.name ?? 'Unknown'}
                  </p>
                  <p className="text-[10px] text-text-tertiary font-mono truncate">
                    {device.address}
                  </p>
                </div>
              </button>
            ))}
            <button
              onClick={handleScan}
              className="w-full text-center text-[10px] text-text-tertiary hover:text-text-primary mt-1 transition-colors"
            >
              Scan again
            </button>
          </div>
        )}

        {/* Connected device */}
        {isConnected && (
          <div className="space-y-2">
            <div className="flex items-center gap-2">
              <div className="w-6 h-6 rounded-md bg-accent-soft flex items-center justify-center shrink-0">
                <Bluetooth className="w-3 h-3 text-accent" />
              </div>
              <div className="min-w-0 flex-1">
                <p className="text-xs font-semibold text-text-primary truncate">
                  {connectedDeviceName}
                </p>
                <div className="flex items-center gap-1">
                  {lockState === 'locked' ? (
                    <Lock className="w-2.5 h-2.5 text-warning" />
                  ) : (
                    <Unlock className="w-2.5 h-2.5 text-success" />
                  )}
                  <span className={`text-[10px] ${lockState === 'locked' ? 'text-warning' : 'text-success'}`}>
                    {lockState === 'locked' ? 'Locked' : 'Unlocked'}
                  </span>
                </div>
              </div>
            </div>
            <button
              onClick={handleDisconnect}
              className="w-full flex items-center justify-center gap-1 px-2 py-1 text-[10px] font-medium rounded text-text-tertiary hover:text-danger hover:bg-danger-soft transition-colors"
            >
              <Unplug className="w-2.5 h-2.5" />
              Disconnect
            </button>
          </div>
        )}
      </div>

      {/* Divider */}
      {isUnlocked && layers.length > 0 && (
        <div className="h-px bg-border-default mx-3" />
      )}

      {/* Layers section */}
      {isUnlocked && layers.length > 0 && (
        <div className="px-3 py-3 flex-1 overflow-y-auto">
          <h3 className="text-[10px] font-semibold text-text-tertiary uppercase tracking-wider mb-2">
            Layers
          </h3>
          <div className="space-y-0.5">
            {layers.map((layer, index) => (
              <button
                key={layer.id}
                onClick={() => onSelectLayer(index)}
                className={`w-full flex items-center gap-2 rounded-md px-2 py-1.5 text-left transition-colors ${
                  index === selectedLayerIndex
                    ? 'bg-accent-soft text-accent-text'
                    : 'text-text-secondary hover:text-text-primary hover:bg-surface-inset'
                }`}
              >
                <div
                  className={`w-1.5 h-1.5 rounded-full shrink-0 ${
                    index === selectedLayerIndex ? 'bg-accent' : 'bg-border-default'
                  }`}
                />
                <span className="text-xs font-medium truncate">
                  {layer.name || `Layer ${layer.id}`}
                </span>
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Spacer when no layers */}
      {!(isUnlocked && layers.length > 0) && <div className="flex-1" />}

      {/* Bottom actions */}
      <div className="px-3 pb-3 space-y-2">
        {hasUnsavedChanges && (
          <div className="space-y-1.5">
            <p className="text-[10px] text-warning/80">Unsaved changes</p>
            <div className="flex gap-1.5">
              <button
                onClick={handleSave}
                className="flex-1 flex items-center justify-center gap-1 px-2 py-1.5 text-[11px] font-medium rounded-md bg-accent text-text-inverted hover:opacity-90 transition-colors"
              >
                <Save className="w-3 h-3" />
                Save
              </button>
              <button
                onClick={handleDiscard}
                className="flex-1 flex items-center justify-center gap-1 px-2 py-1.5 text-[11px] font-medium rounded-md bg-surface-inset text-text-primary hover:bg-border-default border border-border-default transition-colors"
              >
                <Undo2 className="w-3 h-3" />
                Discard
              </button>
            </div>
          </div>
        )}
      </div>
    </aside>
  )
}
