import { create } from 'zustand'
import { immer } from 'zustand/middleware/immer'

export type StudioConnectionState = 'disconnected' | 'scanning' | 'connecting' | 'connected'
export type LockState = 'locked' | 'unlocked'

export interface DiscoveredDevice {
  name: string | null
  address: string
}

export interface BindingPayload {
  behavior_id: number
  param1: number
  param2: number
}

export interface LayerPayload {
  id: number
  name: string
  bindings: BindingPayload[]
}

export interface KeyAttrsPayload {
  width: number
  height: number
  x: number
  y: number
  r: number
  rx: number
  ry: number
}

export interface LayoutPayload {
  name: string
  keys: KeyAttrsPayload[]
}

export interface BehaviorPayload {
  id: number
  display_name: string
}

interface StudioState {
  connectionState: StudioConnectionState
  scannedDevices: DiscoveredDevice[]
  connectedDeviceName: string | null
  lockState: LockState
  layers: LayerPayload[]
  availableLayers: number
  physicalLayouts: LayoutPayload[]
  activeLayoutIndex: number
  behaviors: BehaviorPayload[]
  hasUnsavedChanges: boolean
  error: string | null

  setConnectionState: (state: StudioConnectionState) => void
  setScannedDevices: (devices: DiscoveredDevice[]) => void
  setConnectedDevice: (name: string | null) => void
  setLockState: (state: LockState) => void
  setKeymap: (keymap: { layers: LayerPayload[]; available_layers: number }) => void
  setPhysicalLayouts: (layouts: LayoutPayload[], activeIndex: number) => void
  setBehaviors: (behaviors: BehaviorPayload[]) => void
  setUnsavedChanges: (has: boolean) => void
  setError: (error: string | null) => void
  reset: () => void
}

const initialState = {
  connectionState: 'disconnected' as StudioConnectionState,
  scannedDevices: [] as DiscoveredDevice[],
  connectedDeviceName: null as string | null,
  lockState: 'locked' as LockState,
  layers: [] as LayerPayload[],
  availableLayers: 0,
  physicalLayouts: [] as LayoutPayload[],
  activeLayoutIndex: 0,
  behaviors: [] as BehaviorPayload[],
  hasUnsavedChanges: false,
  error: null as string | null,
}

export const useStudioStore = create<StudioState>()(
  immer((set) => ({
    ...initialState,

    setConnectionState: (connectionState) => set((state) => {
      state.connectionState = connectionState
    }),

    setScannedDevices: (devices) => set((state) => {
      state.scannedDevices = devices
    }),

    setConnectedDevice: (name) => set((state) => {
      state.connectedDeviceName = name
    }),

    setLockState: (lockState) => set((state) => {
      state.lockState = lockState
    }),

    setKeymap: (keymap) => set((state) => {
      state.layers = keymap.layers
      state.availableLayers = keymap.available_layers
    }),

    setPhysicalLayouts: (layouts, activeIndex) => set((state) => {
      state.physicalLayouts = layouts
      state.activeLayoutIndex = activeIndex
    }),

    setBehaviors: (behaviors) => set((state) => {
      state.behaviors = behaviors
    }),

    setUnsavedChanges: (has) => set((state) => {
      state.hasUnsavedChanges = has
    }),

    setError: (error) => set((state) => {
      state.error = error
    }),

    reset: () => set((state) => {
      Object.assign(state, initialState)
    }),
  }))
)
