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
