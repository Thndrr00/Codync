import type { ArtifactSlide } from '@shared/artifacts'
import { Button } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'

/**
 * A deck's slides across the top of its viewer: a thumbnail each, the one shown marked, and a check on the slides
 * the user approved (`setSlideApproval`).
 */
export function ArtifactDeckRail({
  slides,
  index,
  onSelect,
  approved,
}: {
  slides: ArtifactSlide[]
  index: number
  onSelect: (index: number) => void
  /** Whether the slide at a position (0-based) is approved. */
  approved?: (index: number) => boolean
}) {
  const tr = useTr()
  return (
    <div className="artifact-deck-rail" role="tablist" aria-label={tr('Slides')}>
      {slides.map((slide, i) => {
        const checked = approved?.(i) ?? false
        return (
          <button
            key={i}
            role="tab"
            aria-selected={i === index}
            aria-label={`${i + 1}. ${slide.title}${checked ? ` · ${tr('Approved')}` : ''}`}
            className={i === index ? 'artifact-slide active' : 'artifact-slide'}
            title={slide.title}
            onClick={() => onSelect(i)}
          >
            <span className="artifact-slide-number">
              {i + 1}
              {checked ? (
                <span className="artifact-slide-approved" title={tr('Approved')}>
                  <Icon name="checkmark" size={10} weight="bold" />
                </span>
              ) : null}
            </span>
            <span className="artifact-slide-title">{slide.title}</span>
          </button>
        )
      })}
    </div>
  )
}

/** The speaker notes of the slide shown, under it; nothing when the slide has none. */
export function ArtifactDeckNotes({ slide }: { slide?: ArtifactSlide }) {
  const tr = useTr()
  if (!slide?.notes) return null
  return (
    <div className="artifact-deck-notes" aria-label={tr('Speaker notes')}>
      <span>{slide.notes}</span>
    </div>
  )
}

/**
 * The slide shown in the deck's viewer and its place in the review: approving it is `setSlideApproval`, and the
 * deck is approved once every slide is.
 */
export function ArtifactDeckApproval({ approved, busy, onApprove }: { approved: boolean; busy: boolean; onApprove: () => void }) {
  const tr = useTr()
  return (
    <div className="artifact-deck-approval" aria-label={tr('Slide approval')}>
      <HStack gap={10} grow>
        <Text as="span" size="caption" tone={approved ? 'secondary' : 'text'} grow>
          {approved ? tr('This slide is approved.') : tr('This slide still needs your look.')}
        </Text>
        <Button kind="secondary" disabled={approved || busy} onClick={onApprove}>
          {approved ? tr('Approved') : busy ? tr('Approving…') : tr('Approve slide')}
        </Button>
      </HStack>
    </div>
  )
}
