/**
 * A tall Mermaid diagram gets a fade at its bottom edge and a hover arrow that scrolls it
 * (OpenBot 0.73.0). Short diagrams stay as they are: no fade, no arrow to click.
 */
export interface MermaidFade {
  /** Whether the diagram is taller than the frame and needs the bottom fade. */
  faded: boolean
  /** Whether the hover scroll arrow is shown. */
  arrow: boolean
  className: string
}

export function mermaidFade(lines: number, maxLines = 16): MermaidFade {
  const count = Number.isFinite(lines) ? Math.max(0, Math.floor(lines)) : 0
  const tall = count > maxLines
  return { faded: tall, arrow: tall, className: tall ? 'md-mermaid tall' : 'md-mermaid' }
}
