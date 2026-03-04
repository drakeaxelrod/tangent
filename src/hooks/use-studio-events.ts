import { useEffect } from 'react'
import { listen } from '@tauri-apps/api/event'
import { useStudioStore, type LockState } from '@/stores/studio-store'

export function useStudioEvents() {
  const { setLockState, setUnsavedChanges } = useStudioStore()

  useEffect(() => {
    const listeners = [
      listen<string>('studio:lock-state-changed', (event) => {
        setLockState(event.payload as LockState)
      }),
      listen<boolean>('studio:unsaved-changes', (event) => {
        setUnsavedChanges(event.payload)
      }),
    ]

    return () => {
      listeners.forEach((p) => p.then((unlisten) => unlisten()))
    }
  }, [setLockState, setUnsavedChanges])
}
