import type { ReactNode } from 'react'
import { artifactDeviceLabel, type ArtifactDevice } from '@shared/artifacts'

/**
 * The frame an artifact is shown in ("View in"): its own page at full size, or a phone or desktop screen around it, so
 * a deck made for a phone reads at the size its maker designed.
 */
export function ArtifactDeviceFrame({ device, children }: { device: ArtifactDevice; children: ReactNode }) {
  if (device === 'none') return <>{children}</>
  return (
    <div className={`artifact-device ${device}`} role="group" aria-label={artifactDeviceLabel(device)}>
      <div className="artifact-device-screen">{children}</div>
      {device === 'iphone' ? <span className="artifact-device-island" aria-hidden="true" /> : null}
      {device === 'pixel' ? <span className="artifact-device-camera" aria-hidden="true" /> : null}
    </div>
  )
}

/** The chrome a card's thumbnail takes from the picked frame, so it shows the artifact as the viewer does. */
export function ArtifactCardFrame({ device }: { device: ArtifactDevice }) {
  if (device === 'none') return null
  return <span className={`artifact-card-frame ${device}`} aria-hidden="true" />
}
