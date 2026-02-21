import { TitleBar } from '@/components/title-bar'
import { useTauriEvents } from '@/hooks/use-tauri-events'
import { StatusPanel } from '@/components/status-panel'
import { KeyLog } from '@/components/key-log'

function App() {
  useTauriEvents()

  return (
    <div className="h-screen flex flex-col bg-zinc-950 text-zinc-100">
      <TitleBar />
      <div className="flex-1 p-6 overflow-auto">
        <h1 className="text-xl font-bold tracking-tight mb-1">Tangent</h1>
        <p className="text-zinc-500 text-sm mb-6">Software keyboard central</p>

        <div className="grid grid-cols-2 gap-6">
          <div>
            <h2 className="text-sm font-medium text-zinc-400 mb-3">Controls</h2>
            <StatusPanel />
          </div>
          <div>
            <h2 className="text-sm font-medium text-zinc-400 mb-3">Key Events</h2>
            <KeyLog />
          </div>
        </div>
      </div>
    </div>
  )
}

export default App
