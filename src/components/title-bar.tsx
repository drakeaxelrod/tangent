import { getCurrentWindow } from '@tauri-apps/api/window'
import { Minus, Square, X } from 'lucide-react'

export function TitleBar() {
  const appWindow = getCurrentWindow()

  return (
    <div
      data-tauri-drag-region
      className="h-8 flex items-center justify-between bg-zinc-900 select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 px-3">
        <span data-tauri-drag-region className="text-xs font-semibold text-zinc-400 tracking-wide">
          TANGENT
        </span>
      </div>

      <div className="flex h-full">
        <button
          onClick={() => appWindow.minimize()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-zinc-700 transition-colors"
        >
          <Minus size={14} strokeWidth={1.5} color="#a1a1aa" />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-zinc-700 transition-colors"
        >
          <Square size={12} strokeWidth={1.5} color="#a1a1aa" />
        </button>
        <button
          onClick={() => appWindow.close()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-red-600 transition-colors"
        >
          <X size={14} strokeWidth={1.5} color="#a1a1aa" />
        </button>
      </div>
    </div>
  )
}
