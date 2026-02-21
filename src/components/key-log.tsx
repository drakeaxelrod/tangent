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
