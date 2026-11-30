/**
 * A chat picture retries its first failed loads (OpenBot 0.81.3, `triage-18302`). A short download
 * failure shows the loading frame and tries again after 1 s, 3 s and 10 s; only after the last try,
 * about 15 seconds in all, does the picture say "Image unavailable". Pure, so the schedule is tested
 * without a DOM.
 */
export const IMAGE_RETRY_DELAYS_MS: readonly number[] = [1_000, 3_000, 10_000]

/** The point after which a picture that still fails may say it is unavailable. */
export const IMAGE_UNAVAILABLE_AFTER_MS = 15_000

/** The wait before retry `attempt` (0 is the first retry), or null when there is no try left. */
export function image_retry_delay(attempt: number): number | null {
  return Number.isInteger(attempt) && attempt >= 0 ? (IMAGE_RETRY_DELAYS_MS[attempt] ?? null) : null
}

/** How long every retry waits together; kept under the "about 15 seconds" promise. */
export function image_retry_total_ms(): number {
  return IMAGE_RETRY_DELAYS_MS.reduce((total, delay) => total + delay, 0)
}

/** Whether a picture with `failures` failed loads is still trying, rather than unavailable. */
export function image_retrying(failures: number): boolean {
  return image_retry_delay(failures) !== null
}
