import { TitleBar } from '@/components/title-bar'
import { useTauriEvents } from '@/hooks/use-tauri-events'
import { useEngineStore } from '@/stores/engine-store'

function App() {
  useTauriEvents()
  const status = useEngineStore((s) => s.status)

  return (
    <div className="h-screen flex flex-col bg-zinc-950 text-zinc-100">
      <TitleBar />
      <div className="flex-1 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold tracking-tight">Tangent</h1>
          <p className="text-zinc-400 mt-2">Software keyboard central</p>
          <p className="text-zinc-500 mt-4 text-sm">
            Status: <span className="text-zinc-300">{status}</span>
          </p>
        </div>
      </div>
    </div>
  )
}

export default App
