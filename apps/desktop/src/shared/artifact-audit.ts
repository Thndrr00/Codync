/**
 * An artifact's audit and its measurements (`artifactAudit`, `artifactMetrics`, `visualTestAll`).
 *
 * The numbers come from the page as it renders: the desktop measures its viewer frame in the main
 * process (`main/artifacts-audit.ts`) and reports them to the host, which keeps the last run and
 * says how each number moved. The audit is the same shape whether axe-core answered or, when it
 * isn't vendored, the host's own lint.
 */

/** One finding of an audit: a violation axe-core found, or a line of the host's lint. */
export interface ArtifactAuditIssue {
  level: 'error' | 'warning'
  rule: string
  message: string
  /** The CSS selector of the element the finding is about; null for page-wide lint advice. */
  selector: string | null
  source: 'axe' | 'lint'
}

/** The merged audit (`artifactAudit`). `source` is `axe` when the vendored copy ran, else `lint`. */
export interface ArtifactAudit {
  issues: ArtifactAuditIssue[]
  source: 'axe' | 'lint'
}

/** What axe-core answered in the artifact's frame, before the host merges it with its lint. */
export interface ArtifactAuditReport {
  source: 'axe' | 'lint'
  violations: unknown[]
}

/** Lighthouse-lite numbers measured from the rendered page. */
export interface ArtifactMetrics {
  /** The document and everything it loaded, in bytes. */
  bytes: number
  /** The DOM element count. */
  nodes: number
  images: number
  /** The bytes the page's images took. */
  imageBytes: number
  /** Font faces the page has: its stylesheet's plus the ones it loaded. */
  fonts: number
  /** Largest contentful paint, in milliseconds; 0 when the page reported none. */
  lcp: number
}

/** One stored measurement (`artifactMetrics`). */
export interface ArtifactMetricRun {
  metrics: ArtifactMetrics
  at: number
}

/** How each number moved since the run before; null on the first run. */
export interface ArtifactMetricDeltas {
  bytes: number
  nodes: number
  images: number
  imageBytes: number
  fonts: number
  lcp: number
}

/** The last run, the one before it and their deltas (`artifactMetrics`). */
export interface ArtifactMetricsReport {
  artifactId: string
  /** Null when nothing was ever measured for this artifact. */
  metrics: ArtifactMetrics | null
  at: number | null
  previous: ArtifactMetricRun | null
  deltas: ArtifactMetricDeltas | null
}

/** The batch visual test (`visualTestAll`): every artifact that moved, most changed first. */
export interface ArtifactVisualBatch {
  changed: { artifactId: string; percent: number }[]
  /** How many published artifacts were compared. */
  total: number
  /** Baselines written because the artifact had none. */
  stored: number
  /** Artifacts that couldn't render. */
  failed: { artifactId: string; error: string }[]
}
