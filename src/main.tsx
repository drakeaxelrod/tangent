import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { ThemeProvider } from '@/lib/theme'
import './index.css'
import App from './App.tsx'
import { OverlayApp } from './OverlayApp.tsx'

const windowLabel = getCurrentWindow().label

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <ThemeProvider>
      {windowLabel === 'overlay' ? <OverlayApp /> : <App />}
    </ThemeProvider>
  </StrictMode>,
)
