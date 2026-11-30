import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { test } from 'node:test'
import { ARTIFACT_APPROVAL_LABELS, ARTIFACT_QUIET_PARAM, artifactDocument, artifactFrameURL, artifactImplementationPrompt, artifactProvenanceLine, artifactQuote, artifactSlideApproval, artifactSlideApproved, artifactTweaks, artifactWatermark, artifactWatermarkDocument, followsUser, hasLibrary, isArtifactURL, isArtifactViewer, readArtifactHTML, REDUCED_MOTION_STYLE, reviewCompareSummary, type Artifact } from './artifacts.ts'
import { FILE_CHUNK_SIZE } from './files.ts'

function version(text: string, updatedAt: number) {
  const bytes = Buffer.from(text)
  const sha256 = createHash('sha256').update(bytes).digest('hex')
  const artifact: Artifact = { id: 'a', botId: 'b', title: 'Report', size: bytes.length, sha256, createdAt: 0, updatedAt }
  return { bytes, artifact }
}

/** A host whose `readArtifact` answers from each version in turn, staying on the last one. */
function host(...versions: ReturnType<typeof version>[]) {
  const offsets: number[] = []
  const read = async (offset: number) => {
    const { bytes, artifact } = versions[Math.min(offsets.length, versions.length - 1)]!
    offsets.push(offset)
    return { data: bytes.subarray(offset, offset + FILE_CHUNK_SIZE).toString('base64'), size: artifact.size, artifact }
  }
  return { read, offsets }
}

test('an artifact republished while it is read is read again from its start', async () => {
  const first = version('a'.repeat(FILE_CHUNK_SIZE + 10), 1)
  const second = version('b'.repeat(FILE_CHUNK_SIZE + 20), 2)
  const { read, offsets } = host(first, second)
  const html = await readArtifactHTML(read)
  assert.equal(html.artifact.updatedAt, 2)
  assert.deepEqual(Buffer.from(html.bytes), second.bytes)
  assert.deepEqual(offsets, [0, FILE_CHUNK_SIZE, 0, FILE_CHUNK_SIZE], 'never one version spliced onto another')
})

test('HTML that fails its digest is refused', async () => {
  const stored = version('<h1>Hi</h1>', 1)
  const { read } = host({ ...stored, bytes: Buffer.from('<h1>Ho</h1>') })
  await assert.rejects(readArtifactHTML(read), /integrity/)
})

test('the Library needs a host that has it, and only a card takes messages about its artifact', () => {
  assert.equal(hasLibrary('2.25.0'), true)
  assert.equal(hasLibrary('2.24.3'), false)
  assert.equal(hasLibrary(undefined), false)
  const { artifact } = version('x', 1)
  assert.equal(artifactQuote(artifact), null, 'a routine published it')
  assert.deepEqual(artifactQuote({ ...artifact, entryId: 'e' }), { id: 'e', author: 'b', text: 'Artifact: Report', artifact: 'a' })
})

test('an artifact says what it follows in one line, and nothing from an older host', () => {
  assert.equal(artifactProvenanceLine(undefined), null)
  assert.equal(artifactProvenanceLine({ at: 1 }), null)
  assert.equal(
    artifactProvenanceLine({ designSystem: 'Terminal', designProject: 'acme', at: 1 }),
    'Follows Terminal · OpenDesign acme',
  )
  assert.equal(artifactProvenanceLine({ designProject: 'acme', at: 1 }), 'OpenDesign acme')
  assert.equal(
    artifactProvenanceLine({ designSystem: 'Terminal', template: 'Landing page', at: 1 }),
    'Follows Terminal · Landing page',
  )
})

test('a deck slide is approved on its own, and an older host approves none', () => {
  const deck: Artifact = {
    id: 'a', botId: 'b', title: 'Deck', size: 1, sha256: '0'.repeat(64), createdAt: 0, updatedAt: 1,
    kind: 'deck', slides: [{ title: 'One' }, { title: 'Two' }],
  }
  assert.equal(artifactSlideApproval(deck, 0), undefined, 'nothing looked at yet')
  assert.equal(artifactSlideApproved(deck, 0), false)
  const approved: Artifact = { ...deck, slideApproval: [{ index: 0, status: 'approved' }, { index: 1, status: 'in_review' }] }
  assert.equal(artifactSlideApproval(approved, 0), 'approved')
  assert.equal(artifactSlideApproved(approved, 0), true)
  assert.equal(artifactSlideApproved(approved, 1), false, 'in review is not approved')
  assert.equal(artifactSlideApproved(approved, 2), false, 'a slide the deck does not have')
})

test('the implement message names the artifact, its file and what the bot should do', () => {
  const { artifact } = version('x', 1)
  const prompt = artifactImplementationPrompt({ ...artifact, title: 'Pricing page', path: '/data/bots/b/artifacts/a.html' })
  assert.equal(
    prompt,
    'Implement the artifact "Pricing page" (id a) as real code in this workspace. Read its HTML at /data/bots/b/artifacts/a.html, create a branch, make the smallest set of changes, run the project\'s checks, and open a PR if a remote is configured; otherwise summarize the diff.',
  )
  assert.match(artifactImplementationPrompt(artifact), /Read its HTML with list_artifacts, create a branch/, 'an older host names no file')
})

test('an artifact opens only what the user just followed in its viewer', () => {  const viewer = artifactFrameURL('a1', 5, false)
  const card = artifactFrameURL('a1', 5, true)
  assert.equal(isArtifactURL(card), true)
  assert.equal(isArtifactURL('https://example.com/'), false)
  assert.equal(isArtifactViewer(viewer), true)
  assert.equal(isArtifactViewer(card), false, 'a card opens nothing')
  assert.equal(isArtifactViewer('https://example.com/'), false)
  assert.equal(isArtifactViewer(undefined), false)
  assert.equal(followsUser(1_500, 1_000, 1_600), true, 'a click after the viewer loaded')
  assert.equal(followsUser(900, 1_000, 1_100), false, 'a redirect on load right after the click that opened the viewer')
  assert.equal(followsUser(1_500, 1_000, 3_000), false, 'a script acting long after the last click')
  assert.equal(followsUser(0, 0, 10), false, 'no input yet')
})

test('stilled motion is a marker on the frame and a style inside its head', () => {
  const quiet = artifactFrameURL('a1', 5, false, true)
  assert.equal(quiet, 'codync-artifact://a1/?v=5&quiet')
  assert.equal(new URL(quiet).searchParams.has(ARTIFACT_QUIET_PARAM), true)
  assert.equal(isArtifactViewer(quiet), true, 'a quiet viewer is still a viewer')
  assert.equal(artifactFrameURL('a1', 5, true, true), 'codync-artifact://a1/?v=5&preview&quiet')
  assert.equal(artifactFrameURL('a1', 5, false), 'codync-artifact://a1/?v=5')

  const html = '<!doctype html><html><head><title>T</title></head><body></body></html>'
  const injected = artifactDocument(html, REDUCED_MOTION_STYLE)
  assert.equal(injected, `<!doctype html><html><head>${REDUCED_MOTION_STYLE}<title>T</title></head><body></body></html>`)
  assert.equal(artifactDocument('<p>Fragment</p>', REDUCED_MOTION_STYLE), `${REDUCED_MOTION_STYLE}<p>Fragment</p>`)
  assert.equal(artifactDocument(html, ''), html, 'nothing to add leaves the document untouched')
})

test('a watermark is an escaped corner label just before the body ends', () => {
  const html = '<!doctype html><html><head></head><body><p>Report</p></body></html>'
  const markup = artifactWatermark('Draft <review>')
  assert.match(markup, /position:fixed/)
  assert.match(markup, /right:12px/)
  assert.match(markup, /Draft &lt;review&gt;/)
  const withLabel = artifactWatermarkDocument(html, markup)
  assert.ok(withLabel.endsWith(`</body></html>`))
  assert.ok(withLabel.includes(`${markup}</body>`), 'the label draws over the page, inside the body')
  assert.equal(artifactWatermarkDocument('<p>Fragment</p>', markup), `<p>Fragment</p>${markup}`)
})

test('a tweaks manifest keeps only known controls, one per id', () => {
  const tweaks = artifactTweaks([
    { id: 'size', label: 'Size', type: 'range', value: 120, min: 10, max: 80, step: 2 },
    { id: 'size', label: 'Again', type: 'toggle', value: true },
    { id: 'theme', label: 'Theme', type: 'select', value: 'dark', options: ['light', 'dark'] },
    { id: 'color', label: 'Color', type: 'select', value: 'blue', options: ['red'] },
    { id: 'draft', label: 'Draft', type: 'toggle', value: 'yes' },
    { id: 'empty', label: 'Empty', type: 'select', value: 'a', options: [] },
    { type: 'toggle', value: true },
    'nope',
  ])
  assert.deepEqual(tweaks.map((tweak) => tweak.id), ['size', 'theme', 'color'])
  assert.deepEqual(tweaks[0], { id: 'size', label: 'Size', type: 'range', value: 80, min: 10, max: 80, step: 2 }, 'clamped, then the repeat dropped')
  assert.equal(tweaks[1]?.value, 'dark')
  assert.equal(tweaks[2]?.value, 'red', 'a choice the options do not hold falls back to the first')
  assert.deepEqual(artifactTweaks(null), [])
  assert.deepEqual(artifactTweaks({ id: 'x' }), [])
})

test('the review room summarises a comparison the way every app does', () => {
  assert.equal(reviewCompareSummary(null), 'No earlier version to compare with.')
  const compare = { at: 1, addedCount: 2, removedCount: 1, added: ['a', 'b'], removed: ['c'], identical: false }
  assert.equal(reviewCompareSummary(compare), '+2 −1 lines')
  assert.equal(reviewCompareSummary({ ...compare, identical: true }), "The text didn't change since that version.")
})

test('changes requested has its own review label', () => {
  assert.equal(ARTIFACT_APPROVAL_LABELS.changes_requested, 'Changes requested')
})
