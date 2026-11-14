import { useSyncExternalStore } from 'react'
import type { ArtifactDevice } from '@shared/artifacts'

/** Where the frame choice is kept: the card's thumbnail and the viewer share it. */
const KEY = 'codync.artifactDevice'
const FRAMES: ReadonlyArray<ArtifactDevice> = ['none', 'iphone', 'pixel', 'desktop']
const listeners = new Set<() => void>()

function stored(): ArtifactDevice {
  const value = localStorage.getItem(KEY) as ArtifactDevice | null
  return value && FRAMES.includes(value) ? value : 'none'
}

function store(device: ArtifactDevice) {
  localStorage.setItem(KEY, device)
  for (const listener of listeners) listener()
}

/**
 * The frame an artifact is shown in: the same choice drives its card's thumbnail and its viewer, so picking "iPhone
 * 15 Pro" in one shows the deck as its maker saw it everywhere.
 */
export function useArtifactDevice(): [ArtifactDevice, (device: ArtifactDevice) => void] {
  const device = useSyncExternalStore(
    (listener) => {
      listeners.add(listener)
      return () => {
        listeners.delete(listener)
      }
    },
    stored,
    () => 'none' as ArtifactDevice,
  )
  return [device, store]
}
