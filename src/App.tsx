import { useState } from 'react'
import { TitleBar } from '@/components/title-bar'
import { Sidebar } from '@/components/sidebar'
import { MainContent } from '@/components/main-content'
import { useTauriEvents } from '@/hooks/use-tauri-events'
import { useStudioEvents } from '@/hooks/use-studio-events'

function App() {
  useTauriEvents()
  useStudioEvents()

  const [selectedLayerIndex, setSelectedLayerIndex] = useState(0)

  return (
    <div className="h-screen flex flex-col bg-surface-base text-text-primary">
      <TitleBar />
      <div className="flex-1 flex overflow-hidden">
        <Sidebar
          selectedLayerIndex={selectedLayerIndex}
          onSelectLayer={setSelectedLayerIndex}
        />
        <main className="flex-1 overflow-hidden">
          <MainContent selectedLayerIndex={selectedLayerIndex} />
        </main>
      </div>
    </div>
  )
}

export default App
