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
