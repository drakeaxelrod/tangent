import { TitleBar } from '@/components/title-bar'

function App() {
  return (
    <div className="h-screen flex flex-col bg-zinc-950 text-zinc-100">
      <TitleBar />
      <div className="flex-1 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold tracking-tight">Tangent</h1>
          <p className="text-zinc-400 mt-2">Software keyboard central</p>
        </div>
      </div>
    </div>
  )
}

export default App
