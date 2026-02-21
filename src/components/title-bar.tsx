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
          <Minus className="w-3.5 h-3.5 text-zinc-400" />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-zinc-700 transition-colors"
        >
          <Square className="w-3 h-3 text-zinc-400" />
        </button>
        <button
          onClick={() => appWindow.close()}
          className="inline-flex items-center justify-center w-10 h-full hover:bg-red-600 transition-colors"
        >
          <X className="w-3.5 h-3.5 text-zinc-400" />
        </button>
      </div>
    </div>
  )
}
