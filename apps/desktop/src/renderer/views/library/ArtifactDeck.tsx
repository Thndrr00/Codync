import type { ArtifactSlide } from '@shared/artifacts'
import { useTr } from '../../lib/use-language'

/** A deck's slides across the top of its viewer: a thumbnail each, the one shown marked. */
export function ArtifactDeckRail({ slides, index, onSelect }: { slides: ArtifactSlide[]; index: number; onSelect: (index: number) => void }) {
  const tr = useTr()
  return (
    <div className="artifact-deck-rail" role="tablist" aria-label={tr('Slides')}>
      {slides.map((slide, i) => (
        <button
          key={i}
          role="tab"
          aria-selected={i === index}
          aria-label={`${i + 1}. ${slide.title}`}
          className={i === index ? 'artifact-slide active' : 'artifact-slide'}
          title={slide.title}
          onClick={() => onSelect(i)}
        >
          <span className="artifact-slide-number">{i + 1}</span>
          <span className="artifact-slide-title">{slide.title}</span>
        </button>
      ))}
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
