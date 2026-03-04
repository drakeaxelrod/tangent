import { useMemo } from 'react'
import { BluetoothSearching, Lock } from 'lucide-react'
import { useStudioStore } from '@/stores/studio-store'
import { KeyboardLayout } from '@/components/keyboard-layout'

interface MainContentProps {
  selectedLayerIndex: number
}

export function MainContent({ selectedLayerIndex }: MainContentProps) {
  const connectionState = useStudioStore((s) => s.connectionState)
  const lockState = useStudioStore((s) => s.lockState)
  const layers = useStudioStore((s) => s.layers)
  const behaviors = useStudioStore((s) => s.behaviors)
  const physicalLayouts = useStudioStore((s) => s.physicalLayouts)
  const activeLayoutIndex = useStudioStore((s) => s.activeLayoutIndex)

  const behaviorMap = useMemo(
    () => new Map(behaviors.map((b) => [b.id, b.display_name])),
    [behaviors],
  )

  const isConnected = connectionState === 'connected'
  const isUnlocked = isConnected && lockState === 'unlocked'
  const selectedLayer = layers[selectedLayerIndex]
  const layout = physicalLayouts[activeLayoutIndex]

  if (isUnlocked && selectedLayer && layout) {
    return (
      <div className="h-full flex items-center justify-center p-6">
        <div className="w-full max-w-4xl">
          <KeyboardLayout
            keys={layout.keys}
            bindings={selectedLayer.bindings}
            behaviorMap={behaviorMap}
          />
        </div>
      </div>
    )
  }

  if (isConnected && lockState === 'locked') {
    return (
      <CenteredMessage
        icon={<Lock className="w-8 h-8 text-warning/60" />}
        title="Keyboard is locked"
        subtitle="Press the studio unlock combo on your keyboard to enable editing."
      />
    )
  }

  if (isUnlocked && (!selectedLayer || !layout)) {
    return (
      <CenteredMessage
        icon={<div className="w-8 h-8 rounded-full border-2 border-accent/40 border-t-accent animate-spin" />}
        title="Loading keymap..."
      />
    )
  }

  return (
    <CenteredMessage
      icon={<BluetoothSearching className="w-8 h-8 text-text-tertiary" />}
      title="No keyboard connected"
      subtitle="Scan for a ZMK keyboard from the sidebar to get started."
    />
  )
}

function CenteredMessage({
  icon,
  title,
  subtitle,
}: {
  icon: React.ReactNode
  title: string
  subtitle?: string
}) {
  return (
    <div className="h-full flex flex-col items-center justify-center text-center px-8">
      <div className="mb-4">{icon}</div>
      <p className="text-sm font-medium text-text-primary">{title}</p>
      {subtitle && (
        <p className="text-xs text-text-tertiary mt-1 max-w-xs">{subtitle}</p>
      )}
    </div>
  )
}
