import { useEngineStore } from '@/stores/engine-store'
import { invoke } from '@tauri-apps/api/core'

export function StatusPanel() {
  const status = useEngineStore((s) => s.status)
  const activeLayer = useEngineStore((s) => s.activeLayer)

  const handleStart = async () => {
    await invoke('start_mock')
  }

  const handleStop = async () => {
    await invoke('stop_mock')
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
        <button
          onClick={handleStart}
          className="px-3 py-1.5 text-xs font-medium rounded-md bg-zinc-800 text-zinc-300 hover:bg-zinc-700 border border-zinc-700 transition-colors"
        >
          Start Mock
        </button>
        <button
          onClick={handleStop}
          className="px-3 py-1.5 text-xs font-medium rounded-md bg-zinc-800 text-zinc-300 hover:bg-zinc-700 border border-zinc-700 transition-colors"
        >
          Stop Mock
        </button>
      </div>

      <div className="flex flex-wrap gap-1">
        {['Q', 'W', 'E', 'R', 'T', 'MO'].map((label, i) => (
          <button
            key={i}
            className="w-12 h-10 text-xs font-medium rounded-md bg-zinc-800 text-zinc-300 hover:bg-zinc-700 border border-zinc-700 transition-colors"
            onMouseDown={() => invoke('send_mock_key', { half: 'left', position: i, pressed: true })}
            onMouseUp={() => invoke('send_mock_key', { half: 'left', position: i, pressed: false })}
          >
            {label}
          </button>
        ))}
        <span className="w-2" />
        {['Y', 'U', 'I', 'O', 'P', 'BS'].map((label, i) => (
          <button
            key={i + 6}
            className="w-12 h-10 text-xs font-medium rounded-md bg-zinc-800 text-zinc-300 hover:bg-zinc-700 border border-zinc-700 transition-colors"
            onMouseDown={() => invoke('send_mock_key', { half: 'right', position: i, pressed: true })}
            onMouseUp={() => invoke('send_mock_key', { half: 'right', position: i, pressed: false })}
          >
            {label}
          </button>
        ))}
      </div>
    </div>
  )
}
