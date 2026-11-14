import { useEffect, useRef, useState } from 'react'
import { ARTIFACT_SCHEME, artifactTweaks, type ArtifactTweak, type ArtifactTweakValue } from '@shared/artifacts'
import { ChoicePicker, Switch } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import './library.css'

type TweakValue = ArtifactTweakValue

/**
 * An artifact's live tweaks (`window.codyncTweaks`): the manifest it posts to its parent, the values the viewer changed
 * since, and the frame they go back into as `{type: 'codync:tweak', id, value}`. A card's preview never listens.
 */
export function useArtifactTweaks(id: string, version: string) {
  const frame = useRef<HTMLIFrameElement | null>(null)
  const [tweaks, setTweaks] = useState<ArtifactTweak[] | null>(null)
  useEffect(() => {
    setTweaks(null)
    const receive = (event: MessageEvent) => {
      // Only the artifact in this viewer's own frame.
      if (event.source !== frame.current?.contentWindow) return
      const data = event.data as { type?: unknown; tweaks?: unknown } | null
      if (!data || data.type !== 'codync:tweaks') return
      setTweaks(artifactTweaks(data.tweaks))
    }
    window.addEventListener('message', receive)
    return () => window.removeEventListener('message', receive)
  }, [id, version])
  const change = (tweak: ArtifactTweak, value: TweakValue) => {
    setTweaks((current) => current?.map((item) => (item.id === tweak.id ? { ...item, value } : item)) ?? null)
    frame.current?.contentWindow?.postMessage({ type: 'codync:tweak', id: tweak.id, value }, `${ARTIFACT_SCHEME}://${id}`)
  }
  return { frame, tweaks, change }
}

/** A compact panel of an artifact's tweaks: range, select and toggle rows, each posting its change into the frame. */
export function ArtifactTweaksPanel({ tweaks, onChange }: { tweaks: ArtifactTweak[]; onChange: (tweak: ArtifactTweak, value: TweakValue) => void }) {
  const tr = useTr()
  const [open, setOpen] = useState(true)
  return (
    <div className={`artifact-tweaks${open ? '' : ' folded'}`}>
      <HStack gap={6} className="artifact-tweaks-head">
        <button className="artifact-tweaks-title" aria-expanded={open} onClick={() => setOpen(!open)}>
          <Icon name="slider.horizontal.3" size={13} weight="medium" color="var(--secondary)" />
          <Text size="caption" weight="semibold">{tr('Tweaks')}</Text>
        </button>
        <button className="artifact-tweaks-close" title={tr(open ? 'Hide tweaks' : 'Show tweaks')} onClick={() => setOpen(!open)}>
          <Icon name={open ? 'chevron.down' : 'chevron.up'} size={10} weight="semibold" color="var(--secondary)" />
        </button>
      </HStack>
      {open ? (
        <VStack gap={8} className="artifact-tweaks-rows">
          {tweaks.map((tweak) => (
            <div key={tweak.id} className="artifact-tweak">
              {tweak.type === 'range' ? (
                <RangeTweak tweak={tweak} onChange={onChange} />
              ) : tweak.type === 'select' ? (
                <HStack gap={8}>
                  <Text size="caption" tone="secondary" truncate grow>{tweak.label}</Text>
                  <ChoicePicker
                    selection={String(tweak.value)}
                    options={(tweak.options ?? []).map((option) => ({ id: option, label: option }))}
                    onChange={(value) => onChange(tweak, value)}
                  />
                </HStack>
              ) : (
                <Switch on={Boolean(tweak.value)} onChange={(value) => onChange(tweak, value)}>
                  <Text size="caption">{tweak.label}</Text>
                </Switch>
              )}
            </div>
          ))}
        </VStack>
      ) : null}
    </div>
  )
}

function RangeTweak({ tweak, onChange }: { tweak: ArtifactTweak; onChange: (tweak: ArtifactTweak, value: number) => void }) {
  const min = tweak.min ?? 0
  const max = tweak.max ?? 100
  const step = tweak.step ?? (max - min) / 100
  const value = Number(tweak.value)
  return (
    <VStack gap={4}>
      <HStack gap={8}>
        <Text size="caption" tone="secondary" truncate grow>{tweak.label}</Text>
        <Text size="caption2" tone="tertiary" className="artifact-tweak-value">{format(value)}</Text>
      </HStack>
      <input
        className="artifact-tweak-range"
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        aria-label={tweak.label}
        onInput={(event) => onChange(tweak, Number(event.currentTarget.value))}
      />
    </VStack>
  )
}

const format = (value: number) => (Number.isInteger(value) ? String(value) : value.toFixed(2).replace(/0+$/, '').replace(/\.$/, ''))
