import { getCurrentWindow } from '@tauri-apps/api/window'
import { Minus, Square, X, Sun, Moon, Monitor } from 'lucide-react'
import { useTheme } from '@/lib/theme'

export function TitleBar() {
  const appWindow = getCurrentWindow()
  const { theme, setTheme } = useTheme()

  const cycleTheme = () => {
    const next = theme === 'system' ? 'light' : theme === 'light' ? 'dark' : 'system'
    setTheme(next)
  }

  const ThemeIcon = theme === 'light' ? Sun : theme === 'dark' ? Moon : Monitor

  return (
    <div
      data-tauri-drag-region
      className="h-8 flex items-center justify-between bg-surface-raised border-b border-border-default select-none"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 px-4">
        <span data-tauri-drag-region className="text-xs font-semibold text-text-tertiary tracking-widest uppercase">
          Tangent
        </span>
      </div>

      <div className="flex h-full items-center">
        <button
          onClick={cycleTheme}
          className="inline-flex items-center justify-center w-8 h-full text-text-tertiary hover:text-text-primary hover:bg-surface-inset transition-colors"
          title={`Theme: ${theme}`}
        >
          <ThemeIcon className="w-3 h-3" />
        </button>
        <button
          onClick={() => appWindow.minimize()}
          className="inline-flex items-center justify-center w-10 h-full text-text-tertiary hover:text-text-primary hover:bg-surface-inset transition-colors"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          className="inline-flex items-center justify-center w-10 h-full text-text-tertiary hover:text-text-primary hover:bg-surface-inset transition-colors"
        >
          <Square className="w-3 h-3" />
        </button>
        <button
          onClick={() => appWindow.close()}
          className="inline-flex items-center justify-center w-10 h-full text-text-tertiary hover:text-danger hover:bg-danger-soft transition-colors"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  )
}
