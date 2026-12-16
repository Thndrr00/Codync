// The read-only bdots-inspired insights a host serves for one bot. The host computes every value;
// clients only render it.

export interface InsightInputSteps {
  headline: string
  tone: string
  icon: string
  steps: number
  typed: string
  count: number
  summary: { key: string; value: string }[]
}

export interface InsightMcpRemote {
  headline: string
  tone: string
  icon: string
  servers: number
  tools: number
  signedIn: number
  secure: boolean
  summary: { key: string; value: string }[]
}

export interface InsightComposio {
  headline: string
  tone: string
  icon: string
  signedIn: boolean
  tools: number
  text: string
  failed: boolean
  expiresAt: number | null
  summary: { key: string; value: string }[]
}

export interface InsightComputerRules {
  headline: string
  tone: string
  icon: string
  actions: number
  browsers: number
  app: string
  masked: string
  line: string
  wait: number
  summary: { key: string; value: string }[]
}

export interface InsightStorage {
  headline: string
  tone: string
  icon: string
  spaces: number
  stale: number
  kept: number
  freed: string
  share: number
  sweep: string
  cleaned: string
  summary: { key: string; value: string }[]
}

export interface InsightGroups {
  headline: string
  tone: string
  icon: string
  members: number
  mentions: number
  answering: number
  lead: string
  paused: boolean
  tile: number
  preview: string
  reply: string
  summary: { key: string; value: string }[]
}

export interface InsightFocusedWindow {
  headline: string
  tone: string
  icon: string
  app: string
  title: string
  own: boolean
  answer: number
  apps: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentUpdates {
  headline: string
  tone: string
  icon: string
  agents: number
  available: number
  current: string
  latest: string
  kind: string
  via: string
  source: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDirectApps {
  headline: string
  tone: string
  icon: string
  apps: number
  open: number
  tools: number
  ranked: number
  best: string
  owned: string
  slug: string
  summary: { key: string; value: string }[]
}

export interface InsightPairGrants {
  headline: string
  tone: string
  icon: string
  kept: number
  cap: number
  full: number
  left: string
  refused: boolean
  soonest: string
  summary: { key: string; value: string }[]
}

export interface InsightOutsideApi {
  headline: string
  tone: string
  icon: string
  keys: number
  mcp: boolean
  tailscale: boolean
  isPublic: boolean
  url: string
  hint: string
  hash: string
  idle: string
  summary: { key: string; value: string }[]
}

export interface InsightLinkedComputer {
  headline: string
  tone: string
  icon: string
  linked: boolean
  name: string
  since: number
  allowed: number
  kind: string
  inside: boolean
  max: number
  refused: boolean
  inbox: string
  file: string
  summary: { key: string; value: string }[]
}

export interface InsightScreenControl {
  headline: string
  tone: string
  icon: string
  held: boolean
  mine: boolean
  canTake: boolean
  via: string
  left: number
  idle: number
  refused: boolean
  text: string
  summary: { key: string; value: string }[]
}

export interface InsightWindowRows {
  headline: string
  tone: string
  icon: string
  rows: number
  known: number
  changes: number
  max: number
  text: string
  line: string
  shown: boolean
  summary: { key: string; value: string }[]
}

export interface InsightMemoryEmbed {
  headline: string
  tone: string
  icon: string
  dims: number
  tokens: number
  mask: number
  similarity: number
  ranked: number
  preview: string
  kind: string
  summary: { key: string; value: string }[]
}

export interface InsightModelCatalog {
  headline: string
  tone: string
  icon: string
  models: number
  batches: number
  stale: boolean
  defaultModel: string | null
  route: string
  line: string
  version: string | null
  own: boolean
  summary: { key: string; value: string }[]
}

export interface InsightGlobalDefaults {
  headline: string
  tone: string
  icon: string
  follows: number
  fields: number
  sameModel: boolean
  mode: string
  provider: string
  kept: number
  dropped: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDictationFlow {
  headline: string
  tone: string
  icon: string
  words: number
  rate: number
  saved: number
  streak: number
  snippets: number
  short: string
  line: string
  text: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceFollowup {
  headline: string
  tone: string
  icon: string
  last: string
  reversible: string | null
  repeat: string | null
  undo: string | null
  leads: number
  remembered: number
  targets: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightReleasePick {
  headline: string
  tone: string
  icon: string
  version: string
  current: string
  newer: boolean
  headlineText: string | null
  size: number
  canReplace: boolean
  announced: boolean
  host: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFocusClock {
  headline: string
  tone: string
  icon: string
  phase: string
  paused: boolean
  clock: string
  left: number | null
  work: number
  rest: number
  stretched: boolean
  pausedClock: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDictationKeys {
  headline: string
  tone: string
  icon: string
  phase: string
  active: boolean
  hold: number
  doubleTap: number
  locked: string
  down: string
  problem: string
  bands: number
  bins: number
  modifier: number | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPillSessions {
  headline: string
  tone: string
  icon: string
  live: number
  working: number
  scope: string
  card: string
  owner: string | null
  silence: number
  turnSilence: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDictationStats {
  headline: string
  tone: string
  icon: string
  period: string
  label: string
  days: number | null
  words: number
  wordsText: string
  dictations: number
  saved: string
  apps: number
  topApp: string | null
  topShare: number | null
  next: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDictationLanes {
  headline: string
  tone: string
  icon: string
  lanes: number
  automatic: number
  best: string | null
  confidence: number
  chosen: boolean
  text: string
  listen: boolean
  joined: string
  summary: { key: string; value: string }[]
}

export interface InsightEchoFilter {
  headline: string
  tone: string
  icon: string
  kept: number
  removed: number
  lag: number | null
  gain: number | null
  frames: number
  margin: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightMailTriage {
  headline: string
  tone: string
  icon: string
  action: string | null
  reason: string | null
  junk: string | null
  banned: string | null
  vip: string | null
  needsText: boolean
  query: number[]
  matched: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightIslandPlacement {
  headline: string
  tone: string
  icon: string
  placement: string
  corner: boolean
  pills: number
  origin: { x: number; y: number }
  island: { x: number; y: number; width: number; height: number }
  arc: { x: number; y: number }
  snap: string | null
  tile: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFocusDisplay {
  headline: string
  tone: string
  icon: string
  phase: string
  paused: boolean
  pill: string
  banner: string | null
  stale: string | null
  percent: number
  pausedLine: string
  polling: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoicePick {
  headline: string
  tone: string
  icon: string
  voice: string | null
  gender: string | null
  quality: string
  count: number
  available: boolean
  label: string | null
  usable: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLinkAdmission {
  headline: string
  tone: string
  icon: string
  slots: number
  free: number
  strangers: number
  strangersFree: number
  known: string
  pressure: string
  hurried: boolean
  firstWait: string | null
  perAddress: number
  refused: boolean
  full: boolean
  admitLine: string
  ticket: { address: string; stranger: boolean; wait: number; label: string } | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightServerPlaces {
  headline: string
  tone: string
  icon: string
  place: string
  server: string
  host: string
  slug: string
  prefix: string
  signedIn: string[]
  accounts: { place: string; id: string; name: string; email: string }[]
  name: string
  cookie: string
  otherCookie: string
  plan: { moves: boolean; signOut: boolean; token: string | null }
  pushed: { kind: string; place: string | null }
  twin: string | null
  shared: string[]
  after: string | null
  returnTo: string | null
  slot: string | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightRoleRowState {
  own: number
  everyone: number
  level: number
  fromEveryone: boolean
}

export interface InsightRoleHolder {
  id: string
  level: number
}

export interface InsightRoleHolders {
  everyone: number
  roles: InsightRoleHolder[]
}

export interface InsightRetries {
  headline: string
  tone: string
  icon: string
  limits: { base: number; cap: number; healthy: number; busy: number; restart: number; delayCap: number }
  steps: number[]
  delays: number[]
  hints: number[]
  reasons: {
    reason: string
    from: number | null
    cap: number | null
    none: number | null
    missing: number | null
  }
  kinds: string[]
  retry: (boolean | null)[]
  waits: number[]
  healthy: boolean[]
  pacer: { first: boolean; second: boolean; queued: boolean; released: boolean; after: boolean; unknown: boolean }
  line: string
}

export interface InsightMessageRefs {
  headline: string
  tone: string
  icon: string
  limits: { excerpt: number }
  paths: { channel: string; thread: string; root: string; file: string; latest: string }
  links: {
    channel: string | null
    thread: string | null
    message: string | null
    remote: boolean
    foreign: boolean
    bad: boolean
    file: { artifact: string; version: number | null } | null
    api: number | null
  }
  keys: string[]
  excerpt: { short: string; long: number }
  reply: {
    id: string
    thread: string | null
    author: string
    authorId: string | null
    name: string
    excerpt: string
    media: string | null
    deleted: boolean
    plain: string | null
    bad: boolean
    none: boolean
  }
  media: (string | null)[]
  local: {
    excerpt: string
    media: string | null
    artifacts: { id: string; title: string }[] | null
    bareExcerpt: string
    bareMedia: string | null
    none: Record<string, never>
  }
  checks: {
    origin: boolean[]
    version: (number | null)[]
    param: (string | null)[]
  }
  line: string
}

export interface InsightTableCell {
  text: string
  link: boolean
}

export interface InsightTableCells {
  headline: string
  tone: string
  icon: string
  limits: { short: number; preview: number; previewed: boolean }
  kinds: string[]
  read: InsightTableCell
  links: boolean[]
  numbers: boolean[]
  counts: boolean[]
  sites: { github: string | null; mobile: string | null; web: string | null; ftp: string | null; bad: string | null; name: string }
  previews: boolean[]
  tsv: string
  breaks: string
  checks: { cells: number[]; kinds: { link: boolean; nope: boolean; text: string }; clean: string }
  line: string
}

export interface InsightSignIn {
  kind: string
  value: string
}

export interface InsightGuards {
  headline: string
  tone: string
  icon: string
  limits: { proofChars: number; access: string; invitation: string; mail: string; mailParam: string }
  redirects: {
    ok: string | null
    plain: string | null
    open: string | null
    decoded: string | null
    control: string | null
    backslash: string | null
    none: string | null
    web: string | null
    http: string | null
    bad: string | null
    empty: string | null
  }
  proofs: { mail: string | null; token: string | null; short: string | null; bad: string | null; none: string | null }
  headers: { early: [string, string][]; none: [string, string][]; state: string | null; stateNone: string | null }
  signin: {
    path: string
    email: string
    invite: InsightSignIn | null
    connect: InsightSignIn | null
    create: InsightSignIn | null
    authorize: InsightSignIn | null
    none: InsightSignIn | null
    empty: InsightSignIn | null
    encoded: string
  }
  workspaces: {
    joining: string | null
    setUp: string | null
    landing: { kind: string; orgId?: string; token?: string }
    studying: { kind: string; orgId?: string; token?: string }
    alone: { kind: string; orgId?: string; token?: string }
    first: string | null
    member: string | null
    none: boolean
  }
  checks: { settingUp: boolean[]; ready: string[]; unsafe: boolean[] }
  line: string
}

export interface InsightScopeGroups {
  headline: string
  tone: string
  icon: string
  limits: { builtin: string; access: string[] }
  keys: { grant: string; builtin: string; safe: string; scope: string; tool: string; name: string; description: string }
  brands: string[]
  groups: { id: string; name: string; note: string; scopes: { key: string; label: string; sensitive: boolean }[] }[]
  custom: { note: string; plain: string; scopes: string[] }
  summary: {
    rows: { id: string; granted: string; gated: string[] }[]
    total: number
    granted: number
    connectors: number
  }
  checks: {
    keys: string[]
    plain: string[]
    gated: string[]
    group: number
    total: number
    connector: string | null
  }
  line: string
}

export interface InsightMessageLength {
  headline: string
  tone: string
  icon: string
  limits: { max: number; near: number; over: number; shows: number }
  sizes: { counted: number; tooLong: boolean[]; ratio: number[]; near: boolean[] }
  joined: string
  plain: string
  formatted: string
  texts: { long: { key: string; length: string; max: string }; over: string }
  refusal: { key: string; length: string | null; max: string | null; fix: string } | null
  fixed: { length: string | null; fix: string } | null
  other: boolean
  long: { clipped: number | null; whole: boolean; again: boolean }
  shown: string[]
  answers: { afterMine: string[]; allMine: string[]; allTheirs: string[]; empty: number; is: boolean[] }
  line: string
}

export interface InsightRecentPlace {
  kind: string
  name: string
  where: { key: string; name: string | null }
  did: string
  face: string | null
  visit: string
  wereAt: string
}

export interface InsightRecents {
  headline: string
  tone: string
  icon: string
  limits: { emptyDmMs: number; toldMax: number }
  places: InsightRecentPlace[]
  target: { to: string; param: string; path: string }
  fallback: string
  visit: {
    told: string[]
    again: boolean
    opened: boolean
    stored: string
    bad: { none: number; nope: number; mixed: string[] }
  }
  conversations: string[]
  sidebar: { recent: string[]; kept: boolean[]; activity: (number | null)[] }
  list: { all: string[]; recent: string[]; at: (number | null)[] }
  line: string
}

export interface InsightChoiceSummaryRow {
  question: string
  letter: string
  label: string
  written: boolean
}

export interface InsightChoiceSend {
  picks: number[]
  others: (string | null)[] | null
}

export interface InsightChoiceCards {
  headline: string
  tone: string
  icon: string
  limits: { letterA: number; answeredCode: string }
  letters: string[]
  keys: { b: number | null; B: number | null; d: number | null; one: number | null; two: number | null; letter: number | null }
  questions: { question: string; options: string[]; other: number }[]
  empty: { step: number; picks: (number | null)[]; others: (string | null)[] }
  first: { step: number; picks: (number | null)[]; send: InsightChoiceSend | null }
  second: { step: number; picks: (number | null)[]; others: (string | null)[]; send: InsightChoiceSend | null }
  moved: { back: number; blocked: number }
  summary: InsightChoiceSummaryRow[]
  reply: { line: string; rows: { question: string; answer: string }[] | null; broken: boolean; none: boolean }
  checks: { answered: boolean[]; other: number[]; open: (number | null)[] }
  line: string
}

export interface InsightChartSegment {
  series: number
  value: number
  from: number
  to: number
  end: boolean
}

export interface InsightChartSeries {
  name: string
  values: number[]
}

export interface InsightChartSpec {
  headline: string
  tone: string
  icon: string
  limits: { points: number; series: number; title: number; label: number; unit: number }
  spec: {
    kind: string
    title: string
    unit: string | null
    vertical: boolean
    stacked: boolean
    labels: string[]
    series: InsightChartSeries[]
  }
  segments: InsightChartSegment[][]
  point: string
  values: string[]
  shares: number[]
  table: { header: string[]; rows: string[][] }
  number: { kind: string; value: number | null; unit: string | null; delta: string | null }
  checks: { bad: boolean; pie: boolean; stacked: boolean; digits: number[]; prefix: boolean[] }
  line: string
}

export interface InsightConsultation {
  agent: string
  id: string
  status: string
  answered: boolean
  question: string
  answer: string | null
}

export interface InsightConsultations {
  headline: string
  tone: string
  icon: string
  limits: { minutes: number; subjectChars: number }
  relay: { line: string | null; text: string; plain: string }
  subject: string
  cut: string
  first: string
  consultations: InsightConsultation[]
  talk: { question: string; messages: string[] } | null
  preview: string
  times: { live: { key: string; time: string }; took: { key: string; time: string }; minutes: string }
  checks: { parse: string[]; answered: string[] }
  line: string
}

export interface InsightMessageMarks {
  headline: string
  tone: string
  icon: string
  limits: { channelUnread: number; badgeMax: number }
  totals: { dms: number; mentions: number; all: number; badge: string; big: string }
  looks: boolean[]
  hidden: boolean[]
  threads: { count: number; waiting: number }
  seen: { id: string | null; readAt: number }
  reads: { user: string; at: number }[]
  pins: { thread: string[]; all: number }
  reactions: {
    total: number
    given: { reaction: string; count: number; mine: boolean }[]
    taken: { reaction: string; count: number }[]
  }
  titles: { first: string; prefix: string; again: string; own: string; ownPrefix: string }
  line: string
}

export interface InsightLinkPill {
  service: string
  icon: string
  text: string
  label: string
  kind: string | null
  name: string | null
  ref: string | null
  color: string | null
}

export interface InsightLinkPills {
  headline: string
  tone: string
  icon: string
  limits: { services: number; pages: number }
  pull: InsightLinkPill | null
  repo: string | null
  merge: { text: string; kind: string | null } | null
  issue: string | null
  sheet: string | null
  customer: string | null
  plain: boolean
  rewritten: boolean
  title: string
  short: string
  decoded: string
  kinds: string[]
  words: string[]
  checks: { parse: boolean[]; rewrite: boolean[]; page: boolean[]; host: string }
  line: string
}

export interface InsightChannelRefPart {
  text: string
  name: string | null
}

export interface InsightChannelRefs {
  headline: string
  tone: string
  icon: string
  limits: { pick: number; nameMax: number }
  parts: InsightChannelRefPart[]
  names: string[]
  query: { start: number; query: string }
  written: { text: string; caret: number }
  options: string[]
  ranks: number[]
  refs: { name: string; id: string }[]
  stored: string | null
  resolved: {
    stored: { id: string; known: string | null } | null
    byName: string | null
    unknown: { id: string; known: boolean } | null
  }
  at: { start: number; name: string } | null
  facts: { key: string; count: number }[]
  checks: { valid: boolean[]; links: boolean[]; start: number }
  line: string
}

export interface InsightQuotePassage {
  text: string
  caret: number
}

export interface InsightPostedQuote {
  text: string
  messageId: string | null
  artifactId: string | null
}

export interface InsightQuotePassages {
  headline: string
  tone: string
  icon: string
  limits: { maxQuotes: number; chars: number; remembered: number }
  passage: string
  lines: string
  inserted: InsightQuotePassage
  insertedStart: InsightQuotePassage
  lead: string[]
  remember: { drafts: number; count: number; sources: string[]; texts: string[]; ids: number[] }
  posted: InsightPostedQuote[]
  checks: { empty: boolean; cut: number; kept: number; kind: { message: string; file: boolean; unknown: boolean } }
  line: string
}

export interface InsightVoiceWord {
  key: string
  time: string | null
}

export interface InsightVoiceNotes {
  headline: string
  tone: string
  icon: string
  limits: { maxMs: number; minMs: number; countdownMs: number; peaks: number; speeds: number[] }
  voice: {
    clip: string
    duration: number
    peaks: number[]
    expiresAt: string | null
    noWords: boolean
    text: string | null
    clock: string
    expired: boolean
  }
  closed: { noWords: boolean | null; length: number | null }
  gone: { expired: boolean | null; length: number | null }
  parts: { typed: string; words: string | null }
  listed: string
  word: InsightVoiceWord
  plain: InsightVoiceWord
  store: { path: string; url: string }
  wave: number[]
  checks: {
    slip: boolean
    countsDown: boolean
    overMax: boolean
    next: number[]
    kept: number
    mic: boolean[]
    askOther: boolean | null
    askOwner: boolean | null
    askFresh: boolean
    askReady: boolean
  }
  line: string
}

export interface InsightRangeSelection {
  a: string
  b: string
  excluded: string[]
}

export interface InsightThreadRanges {
  headline: string
  tone: string
  icon: string
  limits: { gapMs: number; max: number }
  suggested: { first: string; last: string; ids: string[] } | null
  title: string
  span: string
  spanDays: string
  selection: {
    ia: number
    ib: number
    count: number
    from: string | null
    to: string | null
    range: string[]
    included: string[]
    left: string[]
  }
  picked: InsightRangeSelection
  moved: InsightRangeSelection
  stepped: InsightRangeSelection
  runs: { heads: { head: string; rows: string[] }[]; hidden: string[] }
  hidden: string[]
  threads: {
    chips: string[]
    counts: number[]
    anchors: (string | null)[]
    conversations: boolean[]
    work: number
    byItself: boolean[]
  }
  context: InsightRangeSelection | null
  start: { title: string; first: string; last: string; count: number }
  line: string
}

export interface InsightTimelineContext {
  messageId: string
  media: string | null
}

export interface InsightTimelineRow {
  kind: string
  key: string
  iso?: string | null
  message?: string | null
  grouped?: boolean | null
  context?: InsightTimelineContext | null
  approval?: string | null
  run?: string | null
}

export interface InsightTimeline {
  headline: string
  tone: string
  icon: string
  limits: { placeKeptMs: number; groupWindowMs: number }
  counts: { messages: number; approvals: number; runs: number; rows: number; days: number }
  keys: { grouped: number; quoted: number; unshown: number; pending: number }
  order: string[]
  posted: { last: string | null; at: number | null; landed: boolean }
  keysOf: { plain: string; optimistic: string }
  groupedWith: { same: boolean; later: boolean; other: boolean }
  rows: InsightTimelineRow[]
  line: string
}

export interface InsightAudience {
  mode: string
  userIds: string[]
  roleIds: string[]
  consultable: boolean
}

export interface InsightAudienceFlags {
  canTalk: boolean
  plan: boolean | null
  sees: boolean
  opens: boolean
  dm: boolean
  write: boolean
  starts: boolean
  lists: boolean
}

export interface InsightAudienceView {
  headline: string
  tone: string
  icon: string
  modes: string[]
  audience: { everyone: InsightAudience; people: InsightAudience; owner: InsightAudience; legacy: InsightAudience }
  flags: { agent: InsightAudienceFlags; closed: InsightAudienceFlags }
  admits: {
    owner: boolean
    role: boolean
    listed: boolean
    roleListed: boolean
    stranger: boolean
    unknownRoles: boolean
    everyone: boolean
  }
  with: { person: InsightAudience | null; fromEveryone: InsightAudience | null; unknown: InsightAudience | null }
  roles: { talks: boolean[]; on: InsightAudience; off: InsightAudience }
  org: {
    mayAsk: boolean
    mayAskClosed: boolean
    mayAskNo: boolean
    writes: boolean[]
    ownerWrites: boolean
    all: boolean
    notAll: boolean
  }
  call: { member: string | null; first: string | null; none: string | null }
  hidden: string[]
  widens: { more: boolean; same: boolean; ownerOnly: boolean; consult: boolean }
  consultable: { people: boolean; everyone: boolean; ownerPlan: boolean; ownerNoPlan: boolean }
  private: [string | null, boolean | null]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightRolesMatrix {
  headline: string
  tone: string
  icon: string
  limits: { max: number; computersRow: string; steps: number }
  grants: { admin: number; computers: string[]; plain: string[] }
  computers: {
    level: string
    base: string
    dev: string[]
    none: string[]
    everyone: string[]
    everyoneBase: string
  }
  rows: {
    alone: string[]
    withComputers: string[]
    maxKey: number
    maxComputers: number
    levelKey: number
    levelComputers: number
    setKey: string[]
    setComputers: string[]
    clear: string[]
  }
  state: {
    chat: InsightRoleRowState
    agents: InsightRoleRowState
    computers: InsightRoleRowState
    everyone: InsightRoleRowState
  }
  holders: {
    after: string[]
    everyone: string[] | null
    dev: string[] | null
    losing: string[]
    gaining: string[]
  }
  reach: {
    rows: string[]
    everyone: string[]
    all: boolean
    permissions: number
    channels: number
    agents: number
  }
  dialog: {
    everyone: InsightRoleHolders
    ticked: InsightRoleHolders
    from: InsightRoleHolders
    holders: string[]
    all: string[]
    but: string[]
  }
  channels: {
    public: string
    private: string
    roles: string[]
    sees: boolean[]
    kind: string
    kindRoles: string[]
    leavers: string[]
  }
  levels: { chat: string; agents: string; everyone: string; manage: string[]; none: string[] }
  summary: { dev: string[]; admin: string[]; order: string[] }
  line: string
}

export interface InsightOnboardingPreset {
  id: string
  color: string
  eyes: string
  accessory: string
  role: string | null
  nameKey: string
  roleKey: string
  instructionsKey: string
}

export interface InsightOnboardingStep {
  id: string
  optional: boolean
}

export interface InsightRailState {
  steps: string[]
  at: string
  reached: number
  step: string
  waitsForPlan: boolean
  hasPlanStep: boolean
  planLater: boolean
  thinks: boolean
  aiLater: boolean
}

export interface InsightPhoneRail {
  steps: string[]
  at: string
}

export interface InsightOnboarding {
  headline: string
  tone: string
  icon: string
  presets: InsightOnboardingPreset[]
  steps: InsightOnboardingStep[]
  index: {
    workspace: number | null
    agents: number | null
    ai: number | null
    unknown: null
    optional: boolean | null
  }
  count: {
    who: [number, number] | null
    name: [number, number] | null
    agent: [number, number] | null
    plan: [number, number] | null
    ai: [number, number] | null
  }
  rail: {
    area: InsightRailState
    agent: InsightRailState
    plan: InsightRailState
    ai: InsightRailState
    celebrate: InsightRailState
    picked: InsightRailState
    armed: InsightRailState
    planLater: InsightRailState
    custom: InsightRailState
  }
  phone: {
    name: InsightPhoneRail
    business: InsightPhoneRail
    team: InsightPhoneRail
    plan: InsightPhoneRail
    open: InsightPhoneRail
    personal: InsightPhoneRail
  }
  first: { routine: string | null; role: string | null; none: null }
  landing: { paid: string; done: string; skipped: string; personal: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightRightHandGroup {
  key: string
  channel: string | null
  items: string[]
}

export interface InsightRightHandPower {
  id: string
  grants: string[]
}

export interface InsightRightHandMine {
  kind: string
  brain: string | null
  label: string | null
  ownerId: string | null
  provider: string | null
  maker: string | null
}

export interface InsightRightHand {
  headline: string
  tone: string
  icon: string
  defaultName: string
  powers: InsightRightHandPower[]
  flags: {
    rightHand: boolean
    other: boolean
    joins: boolean[]
    reaches: boolean[]
    nameStory: boolean[]
  }
  memory: InsightRightHandGroup[]
  fallback: {
    key: InsightRoutineWords
    platform: InsightRoutineWords
    plan: InsightRoutineWords
    none: InsightRoutineWords
    yours: InsightRoutineWords
    noKey: InsightRoutineWords
  }
  mine: {
    own: InsightRightHandMine | null
    key: InsightRightHandMine | null
    platform: InsightRightHandMine | null
    plan: InsightRightHandMine | null
    nobody: InsightRightHandMine | null
    none: null
  }
  firstVisit: { never: boolean | null; read: boolean | null; unknown: boolean | null }
  scene: string[]
  sceneNone: string[]
  plan: { leads: boolean; noPay: boolean; notRightHand: boolean }
  welcomes: { greeting: boolean; other: boolean }
  teamSetup: { offers: boolean; open: boolean; held: boolean }
  cards: {
    connect: string[]
    connectAfterCard: string[]
    style: string[]
    styleWaiting: string[]
    open: string[]
  }
  answered: boolean[]
  computer: {
    noHome: string | null
    server: string | null
    other: null
    single: string
    yours: string
  }
  audiences: { owner: string; people: string; everyone: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWorkQuestion {
  text: string
  messageId: string | null
}

export interface InsightWorkLine {
  tone: string
  key: string
  values: Record<string, string>
  update: string | null
  question: InsightWorkQuestion | null
  taskNumber: number | null
  stopRunId: string | null
  resultMessageId: string | null
  resultKey: string | null
  threadId: string | null
  next: InsightRoutineWords | null
  pausedUntil: number | null
}

export interface InsightHandedLine {
  tone: string
  stateKey: string
  facts: InsightRoutineWords[]
  whyKey: string | null
  stopRunId: string | null
  resultMessageId: string | null
  question: InsightWorkQuestion | null
}

export interface InsightHandedRow {
  kind: string
  works: number[]
  key: string | null
}

export interface InsightContinuable {
  go: boolean
  continuedRunId: string | null
}

export interface InsightLongWork {
  headline: string
  tone: string
  icon: string
  tones: string[]
  duration: {
    minutes: InsightRoutineWords
    hours: InsightRoutineWords
    hoursMinutes: InsightRoutineWords
  }
  lines: {
    working: InsightWorkLine
    asking: InsightWorkLine
    done: InsightWorkLine
    failed: InsightWorkLine
    canceled: InsightWorkLine
    queued: InsightWorkLine
    paused: InsightWorkLine
    approval: InsightWorkLine
  }
  question: { text: string }
  next: InsightRoutineWords | null
  nextNone: null
  handed: { working: InsightHandedLine; done: InsightHandedLine }
  rows: InsightHandedRow[]
  reports: string[]
  flags: { waits: boolean[]; over: boolean[] }
  continuable: {
    provider: InsightContinuable
    continued: InsightContinuable
    other: InsightContinuable
    none: InsightContinuable
  }
  plan: { progress: { done: number; total: number } | null; none: null }
  status: { two: InsightRoutineWords; many: InsightRoutineWords; wait: InsightRoutineWords }
  talker: { budget: InsightRoutineWords; turn: InsightRoutineWords }
  auto: InsightRoutineWords
  blocked: {
    failed: InsightRoutineWords | null
    paused: InsightRoutineWords | null
    unknown: InsightRoutineWords | null
    none: null
  }
  ends: { failedWhy: string; failed: string; canceledBy: string; canceled: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightBrainSetup {
  brain: string
  machineId: string
  account: string | null
  model: string | null
  effort: string | null
  speed: string | null
  contextTokens: number | null
  onlyOwner: boolean
  autonomy: string | null
}

export interface InsightBrainStartAccount {
  id: string
  kind: string
  label: string
  named: boolean
  email: string | null
  plan: string | null
  mine: boolean
  keyHint: null
  provider: string
}

export interface InsightBrainInput {
  brain: string
  account: string | null
  model: string | null
  effort: string | null
  contextTokens: number | null
}

export interface InsightBrainStart {
  brain: string
  model?: string
  key?: string | null
  contextTokens?: number | null
  machineId?: string
  computer?: string
  account?: InsightBrainStartAccount | null
  input?: InsightBrainInput
  autonomy: string | null
}

export interface InsightBrainFact {
  key: string
  text: string | null
  keyValue: string | null
}

export interface InsightAgentBrain {
  headline: string
  tone: string
  icon: string
  defaultAutonomy: string
  setup: {
    computer: InsightBrainSetup | null
    noSpeed: InsightBrainSetup | null
    model: InsightBrainSetup | null
  }
  results: {
    changes: boolean[]
    sorted: string[]
    takers: string[]
    outcome: { done: number; autonomyOnly: number; missed: number }
    words: {
      same: InsightRoutineWords
      now: InsightRoutineWords
      keeps: InsightRoutineWords
      keepsOwn: InsightRoutineWords
      notAllowed: InsightRoutineWords
      notAllowedNobody: InsightRoutineWords
      admins: InsightRoutineWords
      ownerOf: InsightRoutineWords
      single: InsightRoutineWords
      otherComputer: InsightRoutineWords
      missing: InsightRoutineWords
      failed: InsightRoutineWords
    }
  }
  autonomy: { name: string; words: InsightRoutineWords }
  start: {
    model: InsightBrainStart | null
    computer: InsightBrainStart | null
    notOwner: InsightBrainStart | null
    noRoom: InsightBrainStart | null
  }
  facts: {
    sees: boolean[]
    title: string
    list: InsightBrainFact[]
    quiet: InsightBrainFact[]
    created: { named: string; anonymous: string }
    locked: { owner: InsightRoutineWords; nobody: InsightRoutineWords }
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightQueueWhere {
  key: string
  name: string | null
  text: string | null
}

export interface InsightQueueWait {
  key: string
  runId: string | null
}

export interface InsightQueueWaiting {
  agentId: string
  runId: string
  position: number
}

export interface InsightQueueFan {
  called: number
  answered: number
  working: number
  inLine: number
  failed: number
  order: string[]
}

export interface InsightComputerQueue {
  headline: string
  tone: string
  icon: string
  eta: { soon: number; past: number }
  nth: { one: string; two: string; other: string }
  queue: { working: number; waiting: number; mine: number; full: boolean; allStarted: number | null }
  fill: { kind: string; count: number }[]
  keys: { button: string; idle: string; status: string; free: string }
  allStarted: number | null
  oneInLine: number | null
  purpose: {
    you: InsightRoutineWords
    person: InsightRoutineWords
    someone: InsightRoutineWords
    agent: InsightRoutineWords
    routine: InsightRoutineWords
  }
  where: {
    channel: InsightQueueWhere
    thread: InsightQueueWhere
    dm: InsightQueueWhere
    mine: InsightQueueWhere
    agents: InsightQueueWhere
    hidden: InsightQueueWhere
  }
  left: {
    left: InsightRoutineWords | null
    overdue: InsightRoutineWords | null
    none: null
  }
  start: {
    in: InsightRoutineWords | null
    after: InsightRoutineWords | null
    none: null
  }
  wait: { after: InsightRoutineWords; head: InsightRoutineWords }
  waitingFor: {
    run: InsightQueueWaiting | null
    channel: InsightQueueWaiting | null
    none: null
  }
  waits: { count: number; items: InsightQueueWait[] }
  away: { away: number; past: number }
  fan: {
    states: { handled: string | null; passed: string | null; none: null }
    out: InsightQueueFan | null
    shows: { agent: boolean; human: boolean; none: boolean }
    chips: { nth: InsightRoutineWords; answered: InsightRoutineWords }
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDeletionNote {
  id: string
  key: string
  date: number | null
  made: number | null
}

export interface InsightDeletionProofSend {
  input: Record<string, string>
  ready: boolean
}

export interface InsightDeletion {
  headline: string
  tone: string
  icon: string
  days: number
  codeLength: number
  openSections: string[]
  workspaces: {
    opens: boolean[]
    outOfReach: { none: boolean; one: boolean }
    other: { count: number; order: string[] }
    deletable: { count: number; ids: string[] }
    states: { open: string; suspended: string; deleting: string }
  }
  deletion: {
    due: number
    restorable: boolean[]
    banner: string
    late: string
    byYou: string | null
    by: string | null
    none: string | null
  }
  settings: { open: boolean; closed: boolean; frozen: boolean; kept: boolean; active: boolean }
  account: { text: string; late: string; none: string }
  proof: {
    email: string
    mac: string
    add: string
    password: string
    unknown: string
    code: { input: Record<string, string>; ready: boolean; short: boolean }
    passwordSend: InsightDeletionProofSend
    macSend: { ready: boolean }
    addSend: { ready: boolean }
  }
  stays: { key: string; other: string }
  ways: { onboarding: { people: string; delete: string }; org: { people: string; delete: string } }
  notes: InsightDeletionNote[]
  note: { deleting: string; label: string }
  closes: { with: string; empty: string; unknown: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightRoutineWords {
  key: string
  values: Record<string, string>
  fallback: string | null
}

export interface InsightRoutinePixel {
  status: string
  at: number
  weight: number | null
}

export interface InsightRoutineUsage {
  runs: number
  tokens: number | null
  costUsd: number | null
}

export interface InsightRoutineCron {
  freq: string
  interval: number
  times: string[]
  byWeekday: string[]
  byMonth: number[]
  byMonthDay: number[]
  timezone: string
}

export interface InsightRoutineView {
  headline: string
  tone: string
  icon: string
  busyRunsPerDay: number
  runCodes: string[]
  states: {
    atWork: boolean[]
    stoppable: boolean[]
    stop: { usage: string; running: string }
    continueOffered: boolean[]
  }
  pixels: {
    count: number
    first: InsightRoutinePixel | null
    last: InsightRoutinePixel | null
    statuses: { reported: string | null; waiting: string | null; missed: string | null }
  }
  outcomes: {
    waiting: InsightRoutineWords
    queued: InsightRoutineWords
    stopped: InsightRoutineWords
    provider: InsightRoutineWords
    unknown: InsightRoutineWords
    reported: InsightRoutineWords
    atWork: InsightRoutineWords
    atWorkNone: InsightRoutineWords
  }
  notification: {
    failed: InsightRoutineWords | null
    paused: InsightRoutineWords | null
    silentPause: InsightRoutineWords | null
    other: InsightRoutineWords | null
  }
  target: { channel: string | null; dm: string | null }
  fix: {
    add: string | null
    noChannel: string | null
    take: string | null
    resume: string | null
    archived: string | null
    active: string | null
  }
  refetch: { soon: number | null; past: number | null; none: number | null }
  block: {
    forbidden: string | null
    extraOff: string | null
    extraUsed: string | null
    allowed: string | null
  }
  health: { week: InsightRoutineWords[]; empty: InsightRoutineWords[] | null }
  usage: {
    plan: InsightRoutineUsage | null
    api: InsightRoutineUsage | null
    hidden: InsightRoutineUsage | null
    none: null
  }
  perDay: { hourly: number; daily: number; cron: number; once: number }
  busy: {
    named: InsightRoutineWords | null
    any: InsightRoutineWords | null
    quiet: InsightRoutineWords | null
    cloud: InsightRoutineWords | null
    none: InsightRoutineWords | null
  }
  webhooks: { sentry: string | null; github: string | null; deploy: string | null; none: string | null }
  cron: {
    daily: InsightRoutineCron | null
    weekly: InsightRoutineCron | null
    monthly: InsightRoutineCron | null
    yearly: InsightRoutineCron | null
    hourly: InsightRoutineCron | null
    none: null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightOutageNames {
  first: string
  second: string | null
  more: number
}

export interface InsightOutagePhrase {
  kind: string
  count: number
}

export interface InsightOutageTarget {
  key: string
  machineId: string
  name: string
  platform: string
  managed: boolean
  online: boolean
  brains: string[]
  enabled: boolean
  reason: string | null
  missing: string | null
}

export interface InsightWaitCard {
  kind: string
  machineId?: string
  computer?: string
  waiting?: boolean
  maintenance?: boolean
}

export interface InsightMoveCounts {
  moved: number
  skipped: number
  resumed: number
  stillWaiting: number
  tone: string
}

export interface InsightMachineOutages {
  headline: string
  tone: string
  icon: string
  offlineCodes: string[]
  moveErrors: string[]
  brains: { claudeCode: string; codex: string; opencode: string; unknown: string }
  names: { first: InsightOutageNames; none: InsightOutageNames }
  notice: {
    machineId: string
    computer: string
    platform: string
    first: string
    second: string | null
    more: number
    agentIds: string[]
    tasks: number
  }
  counts: { total: number; tasks: number; serverTasks: number; idle: number }
  phrases: {
    routines: InsightOutagePhrase | null
    conversations: InsightOutagePhrase | null
    tasks: InsightOutagePhrase | null
    none: InsightOutagePhrase | null
  }
  visible: { count: number; first: string | null }
  waiting: { count: number; agents: string[] }
  needed: string[]
  targets: {
    count: number
    enabled: number
    keys: string[]
    first: InsightOutageTarget | null
    offline: InsightOutageTarget | null
    missing: InsightOutageTarget | null
  }
  keys: { default: string | null; picked: string | null; kept: string | null }
  move: { mixed: InsightMoveCounts; clean: InsightMoveCounts }
  cards: {
    waiting: InsightWaitCard
    moved: InsightWaitCard
    maintenance: InsightWaitCard
    back: InsightWaitCard
    unknown: InsightWaitCard
  }
  waits: { offline: boolean; busy: boolean; none: boolean }
  notices: { hidden: string[]; offline: boolean; busy: boolean }
  meta: { brain: string; code: string | null; machineId: string | null } | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightApprovalCase {
  action: string
  risk: string
  traits: string[]
  effect: string | null
  undo: string | null
  warning: string | null
  tone: string | null
}

export interface InsightApprovalChange {
  kind: string | null
  key: string | null
  text: string | null
  none?: InsightApprovalChange | null
}

export interface InsightApprovalReview {
  headline: string
  tone: string
  icon: string
  sqlPrefix: string
  productionKeys: string[]
  actions: string[]
  traits: string[]
  kinds: {
    merge: InsightApprovalCase
    deploy: InsightApprovalCase
    delete: InsightApprovalCase
    send: InsightApprovalCase
    draft: InsightApprovalCase
    read: InsightApprovalCase
    widget: InsightApprovalCase
  }
  sql: { target: string | null; none: string | null }
  always: { offered: boolean; decided: boolean; undeclared: boolean }
  phase: {
    asking: string | null
    scheduled: string | null
    ran: string | null
    lapsed: string | null
    unapproved: string | null
    canceled: string | null
    none: string | null
  }
  ended: {
    pending: number | null
    decided: number | null
    expired: number | null
    lapsed: number | null
    canceled: number | null
  }
  email: { key: string; to: string; more: number }
  draft: { key: string; to: string; more: number }
  text: { key: string | null; text: string | null }
  target: { repo: string | null; channel: string | null; none: string | null }
  place: string | null
  card: { marked: string | null; named: string | null; builtin: string | null }
  detail: { connector: string; email: string; values: string }
  change: InsightApprovalChange
  warning: { warning: string | null; tone: string | null }
  steps: { before: number; after: number }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentOwnerKind {
  kind: string
  id?: string
}

export interface InsightOwnerPatch {
  userId: string | null
  roleId: string | null
}

export interface InsightOwnerInput {
  ownerUserId?: string | null
  ownerRoleId?: string | null
}

export interface InsightAgentOwners {
  headline: string
  tone: string
  icon: string
  prefix: string
  owner: {
    role: InsightAgentOwnerKind
    person: InsightAgentOwnerKind
    none: InsightAgentOwnerKind
    empty: InsightAgentOwnerKind
  }
  flags: {
    hasRole: boolean
    hasEmpty: boolean
    ownsAs: boolean
    ownsOther: boolean
    ownsMe: boolean
    ownsName: boolean
    ownsNoMe: boolean
  }
  values: { role: string; person: string; none: string }
  patch: { role: InsightOwnerPatch; person: InsightOwnerPatch; none: InsightOwnerPatch }
  roleOf: { role: string | null; person: string | null }
  roles: { kept: number; ids: string[] }
  names: { role: string | null; person: string | null; none: string | null }
  split: { can: number; cannot: number }
  sectors: {
    count: number
    order: string[]
    firstGroup: string | null
    firstIndex: number | null
    ungrouped: number
  }
  setups: { before: number; groups: number; firstCount: number }
  inputs: { role: InsightOwnerInput; person: InsightOwnerInput; none: InsightOwnerInput }
  outcome: { done: number; partial: number; failed: number; strictFailed: number }
  said: {
    setKey: string
    noneKey: string
    count: number
    owner: string | null
    onApi: number | null
  }
  toasts: { clean: number; split: number; first: string; hasError: boolean }
  back: { type: string; changes: number; setups: number }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentNote {
  key: string
  channel: string | null
  name: string | null
  context: string | null
  at: number | null
}

export interface InsightAgentLine {
  text: string
  short: string
  time: string | null
  tone: string
  place: InsightAgentNote | null
  at: number | null
}

export interface InsightAgentWork {
  headline: string
  tone: string
  icon: string
  tickMs: number
  returnDayAfterMs: number
  returnsShown: number
  tones: { working: string; you: string; neutral: string }
  states: string[]
  line: {
    working: InsightAgentLine
    elsewhere: InsightAgentLine | null
    you: InsightAgentLine | null
    queued: InsightAgentLine | null
    later: InsightAgentLine | null
    outage: InsightAgentLine | null
    handing: InsightAgentLine | null
    routine: InsightAgentLine | null
    private: InsightAgentLine | null
    none: InsightAgentLine | null
  }
  times: { minutes: string | null; hours: string | null; long: string | null; fresh: string | null }
  text: string
  detail: {
    approval: InsightAgentNote | null
    answer: InsightAgentNote | null
    later: InsightAgentNote | null
    routine: InsightAgentNote | null
    private: InsightAgentNote | null
    queued: InsightAgentNote | null
  }
  handoff: { same: string | null; other: string | null; working: string | null; none: string | null }
  live: { state: string; channel: string | null; count: number } | null
  grammar: { ada: boolean; theo: boolean; iris: boolean; beatriz: boolean }
  thread: {
    needsYou: string | null
    working: string | null
    waiting: string | null
    live: string | null
    later: string | null
    none: string | null
    word: string
    tone: string
  }
  returns: {
    here: number
    other: number
    faces: string[]
    when: string
    whenLabel: string
    near: string
    today: string
    clock: string | null
    clockNear: string | null
    todayClock: string | null
    held: string
    heldElse: string
    short: string
    at: string
  }
  lineText: string
  summary: { key: string; value: string }[]
}

export interface InsightAppClients {
  headline: string
  tone: string
  icon: string
  serverName: string
  tokenPlaceholder: string
  groups: string[]
  clients: {
    total: number
    chat: number
    code: number
    other: number
    last: string
    chatNames: string[]
    codeNames: string[]
  }
  commands: {
    claudeCode: string
    codex: string
    gemini: string
    cline: string
    copilotCli: string
    openclaw: string
  }
  links: { cursor: string; vscode: string; goose: string }
  files: { codex: string; goose: string; hermes: string; continue: string }
  configs: {
    cursor: string
    vscode: string
    gemini: string
    devin: string
    jetbrains: string
    copilotIdes: string
    visualStudio: string
    zed: string
    warp: string
    opencode: string
  }
  grokBot: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAccessLevels {
  headline: string
  tone: string
  icon: string
  levelList: string[]
  areas: string[]
  notInAll: string[]
  filesOnly: string
  words: { sandboxRead: string; driveRead: string; write: string; none: string }
  areasOf: { drive: string; memory: string; artifacts: string; none: string }
  resources: {
    count: number
    connectors: number
    builtins: number
    first: string
    skillsLevel: string
    sandboxWhole: boolean
    driveWhole: boolean
  }
  levels: {
    github: string
    drive: string
    calendar: string
    skills: string
    sandbox: string
    unknown: string
  }
  shared: { same: string | null; differ: string | null; none: string | null }
  next: { none: string; read: string; write: string; custom: string; offList: string }
  tools: { read: number; write: number; custom: number; none: number }
  asks: { read: number; write: number }
  input: { scopes: number; allow: number; deny: number; connectors: number; all: boolean }
  changed: { all: boolean; scopes: number; allow: number; connectors: number }
  classes: { sensitive: string; read: string; write: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightClientVitals {
  headline: string
  tone: string
  icon: string
  probeMs: number
  lagsKept: number
  suspendedMs: number
  returnWindowMs: number
  firstRowsWaitMs: number
  startupWindowMs: number
  platforms: string[]
  lag: { p95: number | null; max: number | null; none: number | null }
  report: {
    heap: number | null
    noHeap: number | null
    noneHeap: number | null
    reconnects: number | null
    noReconnects: number | null
    reads: number
  }
  probe: { counted: number; due: number; suspended: number; suspendedDue: number }
  marks: {
    inView: number | null
    kept: number | null
    launched: number | null
    rows: number | null
    rowsKept: number | null
    since: number | null
    sinceNone: number | null
  }
  wait: {
    ready: boolean
    early: boolean
    pending: boolean
    startup: boolean
    waited: boolean
    notWaited: boolean
    windowOver: boolean
    noWindow: boolean
    skips: boolean
    keeps: boolean
  }
  presence: {
    front: string
    parsed: string
    unknown: string
    probeFront: boolean
    probeAway: boolean
    returns: boolean
    same: boolean
    kept: string
    moved: string
  }
  startup: {
    measured: string[]
    empty: string[]
    warm: boolean | null
    snapshotHit: boolean | null
    requests: number | null
    bundleMs: number | null
    readyMs: number | null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightComputerEntry {
  headline: string
  tone: string
  icon: string
  workspaceKind: string
  phases: string[]
  entry: Record<string, string>
  eta: number | null
  cause: string
  browserOff: string
  asksMe: boolean
  asksOther: boolean
  buttons: { help: string; choose: string; open: string }
  kinds: { cloud: string; managed: string; mac: string; windows: string; linux: string }
  portraits: { held: string; preparing: string; offline: string; online: string }
  setup: { pending: boolean; ready: boolean }
  surface: { held: string; preparing: string; driving: string; offline: string; available: string; page: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSkillPicks {
  one: string[]
  all: string[]
  off: string[]
  count: number
}

export interface InsightSkillHidden {
  repo: string
  connection: string
  app: boolean
  connect: boolean
  askAccess: boolean
}

export interface InsightSkillText {
  body: string
  description: string
}

export interface InsightSkillView {
  id: string
  before: InsightSkillText
  after: InsightSkillText
}

export interface InsightSkillLinks {
  headline: string
  tone: string
  icon: string
  filesShown: number
  toasts: [string, string][]
  picks: InsightSkillPicks
  link: { repo: string; owner: string; none: string }
  hidden: InsightSkillHidden | null
  missing: { repo: string } | null
  repos: { all: number; loja: string[]; none: string[] }
  update: {
    relights: boolean
    other: boolean
    waiting: string | null
    kept: { edited: boolean } | null
  }
  views: InsightSkillView[]
  changes: string[]
  give: number[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAuditBehind {
  kind: string
  name?: string
}

export interface InsightAuditOutcome {
  mood: string
  mark: string
  key: string
}

export interface InsightAuditRows {
  headline: string
  tone: string
  icon: string
  actions: { tool: string; read: string; replied: string; disclosed: string }
  shows: string[]
  hidden: string
  queries: {
    all: Record<string, unknown>
    agent: Record<string, unknown>
    problems: Record<string, unknown>
    waiting: Record<string, unknown>
    people: Record<string, unknown>
  }
  row: {
    operator: boolean
    disclosed: boolean
    said: string | null
    quietSaid: string | null
    hint: string | null
    where: string | null
    dm: string | null
    routine: string | null
  }
  behind: {
    routine: InsightAuditBehind | null
    person: InsightAuditBehind | null
    none: InsightAuditBehind | null
  }
  outcomes: {
    refused: InsightAuditOutcome | null
    approved: InsightAuditOutcome | null
    decided: InsightAuditOutcome | null
    none: InsightAuditOutcome | null
    reason: string
    reasonOther: string
  }
  details: {
    call: [string, unknown][]
    disclosure: [string, unknown][]
    values: { text: string; number: string; list: string }
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightListsLimits {
  headline: string
  tone: string
  icon: string
  context: {
    limits: number[]
    sizes: string[]
    under400: number[]
    under100: number[]
    within: number
    withinNone: number
    auto: { claude: number | null; codex: number | null; agent: number | null }
    choicesWindow: number[]
    choicesPlan: number[]
    choicesNone: number[]
    isLimit: { yes: boolean; no: boolean }
  }
  fields: { instructions: number | null; memory: number | null; unknown: number | null }
  owners: {
    scope: { team: string; mine: string; theirs: string; empty: string }
    split: { team: string[]; mine: string[]; others: string[] }
    tabs: { one: boolean; many: boolean; personal: boolean }
    tab: { hidden: string; picked: string; manager: string; member: string; empty: string }
  }
  retry: {
    busy: boolean
    busyOut: boolean
    proxy: boolean
    proxyOut: boolean
    offline: boolean
    refused: boolean
    otherwise: boolean
    delayBusy: number
    delayProxy: number
    delayCapped: number
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightStoragePart {
  key: string
  gb: number
  light: string
  dark: string
}

export interface InsightComputerStorage {
  sizeGb: number
  usedGb: number
  freeGb: number
  full: boolean
  parts: InsightStoragePart[]
}

export interface InsightMachineSetup {
  headline: string
  tone: string
  icon: string
  codes: { normalized: string; formatted: string; shortCode: string }
  location: { object: string | null; text: string | null; none: string | null; absent: string | null }
  commands: { pair: string; install: string; allow: string; allowPlain: string; quoted: string; plain: string }
  limits: { mac: boolean; windows: boolean; linux: boolean; tools: string[]; brain: string; codex: string }
  folders: { name: string; root: string; ofAgent: string[]; other: string[] }
  storage: InsightComputerStorage | null
  noStorage: InsightComputerStorage | null
  paused: { now: boolean; later: boolean; manual: boolean; off: boolean; none: boolean }
  until: { hour: number | null; tomorrow: number | null; manual: number | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightErrorFacts {
  headline: string
  tone: string
  icon: string
  unreachable: number[]
  continueErrors: string[]
  fixScreen: [string, string][]
  proxy: { unreachable: boolean; refused: boolean }
  code: { unreachable: string | null; none: string | null }
  flagged: { fraud: string | null; other: string | null; ended: string | null }
  canContinue: { busy: boolean; other: boolean }
  email: {
    address: string | null
    code: string | null
    wait: string | null
    other: string | null
    none: string | null
  }
  send: {
    kept: string | null
    offline: string | null
    edit: boolean
    waits: boolean
    waitsProxy: boolean
    fails: boolean
  }
  voice: { retry: boolean; limit: boolean; refused: boolean }
  answer: { offline: boolean; proxy: boolean; refused: boolean }
  session: { ended: boolean; gone: boolean }
  textOnly: { yes: string | null; no: string | null }
  fix: {
    model: string | null
    modelOther: string | null
    account: string | null
    key: string | null
    keyOther: string | null
    none: string | null
  }
  words: { reason: string | null; code: string | null; dotted: string | null; none: string | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLetter {
  subject: string
  body: string
  to: string
  reply: boolean
  toKey: string
}

export interface InsightApprovalOwner {
  userId: string | null
  roleId: string | null
}

export interface InsightApprovalWords {
  headline: string
  tone: string
  icon: string
  reads: { scope: boolean; write: boolean }
  letter: InsightLetter | null
  noLetter: InsightLetter | null
  values: [string, string][]
  long: number
  vault: { key: string | null; app: string | null; empty: string | null }
  split: { apps: string[]; keys: string[] }
  owner: { own: InsightApprovalOwner; agent: InsightApprovalOwner; none: InsightApprovalOwner }
  waits: { asked: string | null; owner: string | null; group: string | null }
  deciding: { plain: string[]; profile: string[]; permission: string[] }
  requester: { yes: boolean; no: boolean }
  outcome: { covering: string; mine: string; superseded: string; expired: string; plain: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightUsagePause {
  kind: string
  state: string
  runId: string | null
  agentId: string
  forUserId: string | null
  source: string
  percent: number
  window: string | null
  plan: string
  resetsAt: string | null
  continuedByUserId: string | null
  continuedAt: string | null
}

export interface InsightCatchUpClosed {
  reason: string
  whoName: string | null
  askers: string[]
  at: number
}

export interface InsightUsageWait {
  runId: string
  count: number
  canceled: boolean
  ended: boolean
  closed: InsightCatchUpClosed | null
  continuedByUserId: string | null
}

export interface InsightUsageLevel {
  used: number
  limit: number
  level: string
}

export interface InsightUsageLimits {
  headline: string
  tone: string
  icon: string
  constants: { answerAnyway: number; storageNear: number; platformCap: string }
  pause: InsightUsagePause | null
  made: InsightUsagePause | null
  canContinue: { admin: boolean; forMe: boolean; owner: boolean; other: boolean }
  wait: InsightUsageWait | null
  old: InsightUsageWait | null
  fix: {
    budget: string | null
    budgetOwner: string | null
    model: string | null
    modelOther: string | null
    plan: string | null
    none: string | null
  }
  accept: { recent: boolean; old: boolean }
  closed: { key: string; admin: boolean; asker: boolean; other: boolean; owner: boolean }
  plan: { limit: boolean; other: boolean; none: boolean }
  members: { full: [number, number] | null; room: [number, number] | null; key: string; one: string }
  refusal: {
    members: string | null
    tooLong: string | null
    storage: string | null
    daily: string | null
    other: string | null
    missing: string | null
  }
  storage: { level: InsightUsageLevel | null; own: InsightUsageLevel | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightChannel {
  id: string
  name: string
  isMember: boolean
}

export interface InsightComposerPart {
  text: string
  name: string | null
}

export interface InsightComposerResolved {
  id: string
  known: InsightChannel | null
}

export interface InsightComposerDraft {
  text: string
  at: number
}

export interface InsightChatComposer {
  headline: string
  tone: string
  icon: string
  pickLimit: number
  draftTtl: number
  maxDrafts: number
  talkLines: { web: number; phone: number }
  parts: InsightComposerPart[]
  refs: Record<string, string>
  resolved: InsightComposerResolved | null
  renamed: InsightComposerResolved | null
  unknown: InsightComposerResolved | null
  options: InsightChannel[]
  query: { start: number; query: string } | null
  queryNone: { start: number; query: string } | null
  inserted: { text: string; caret: number }
  drafts: {
    key: string
    thread: string
    refreshed: InsightComposerDraft | null
    blanked: string[]
    read: string[]
  }
  talks: {
    answers: boolean
    opens: boolean
    selfTalk: boolean
    person: boolean
    joined: boolean
    plain: boolean
  }
  fold: { lead: string; more: number } | null
  short: { lead: string; more: number } | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightChatUsage {
  model: string
  input: number
  output: number
  line: { model: string; tokens: number }
}

export interface InsightReachEntry {
  agentId: string
  handle: string
  reason: string
  consultationId: string | null
  outside: boolean
  keptPrivate: boolean
  noAi: boolean
  routinePost: boolean
  userId: string | null
  key: string
  opens: boolean
}

export interface InsightChatReach {
  headline: string
  tone: string
  icon: string
  window: number
  bottomPx: number
  topics: string[]
  usage: InsightChatUsage | null
  noUsage: { model: string } | null
  motion: { fresh: boolean; old: boolean; loaded: boolean }
  runs: { solo: string; start: string; mid: string; end: string; cut: string }
  bottom: { near: boolean; far: boolean }
  screen: { above: boolean; not: boolean }
  keys: { up: boolean; page: boolean; space: boolean; plainSpace: boolean; down: boolean }
  topicsOf: { dev: string; support: string; marketing: string; data: string; product: string; general: string; none: string }
  suggestions: string[]
  reach: InsightReachEntry[]
  handoffs: string[]
  byAccess: boolean[]
  warnings: string[]
  own: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightS3Input {
  provider: string
  endpoint: string
  region: string
  bucket: string
  prefix: string | null
  pathStyle: boolean
  accessKeyId: string | null
  secretAccessKey: string | null
}

export interface InsightScopeRowView {
  key: string
  label: string
  sensitive: boolean
}

export interface InsightScopeGroup {
  id: string
  name: string
  note: string
  scopes: InsightScopeRowView[]
}

export interface InsightScopeSummaryRow {
  id: string
  name: string
  granted: string
  gated: string[]
}

export interface InsightStorageScopes {
  headline: string
  tone: string
  icon: string
  providers: string[]
  regions: number
  fields: { r2: string[] | null; other: string[] | null }
  inputs: { r2: InsightS3Input; b2: InsightS3Input; s3: InsightS3Input; other: InsightS3Input }
  missing: { r2: string[]; saved: string[]; s3: string[] }
  region: string
  none: string
  form: { endpoint: string; prefix: string; keys: string; empty: string }
  policy: string
  brand: string
  key: string
  scopeKey: string
  groups: InsightScopeGroup[]
  summary: { rows: InsightScopeSummaryRow[]; total: number; granted: number; connectors: number }
  custom: InsightScopeRowView[]
  line: string
  summaryLine: { key: string; value: string }[]
}

export interface InsightNotice {
  kind: string
  text: string
  from: string | null
  refs: Record<string, string>
}

export interface InsightNoticeMember {
  kind: string
  id: string
}

export interface InsightNoticeJoin {
  kind: string
  members: InsightNoticeMember[]
  byUserId: string | null
}

export interface InsightStoppedNotice {
  runId: string
  byUserId: string
  byName: string
  byAgentId: string | null
  byAgentName: string
  label: string
  was: string
  reason: string | null
}

export interface InsightStopper {
  kind: string
  agentId?: string
  userId?: string
}

export interface InsightChatNotices {
  headline: string
  tone: string
  icon: string
  kinds: string[]
  agentOnly: string[]
  notice: InsightNotice | null
  talker: InsightNotice | null
  quiet: boolean
  event: boolean
  returnLine: boolean
  talkerReply: boolean
  waited: boolean
  routine: string | null
  handle: string | null
  skipped: string[] | null
  join: InsightNoticeJoin | null
  github: { comment: string; merged: string; review: string; other: string }
  settled: string[]
  answered: string[]
  answeredNotice: boolean
  report: string | null
  stopped: InsightStoppedNotice | null
  stopper: {
    agent: InsightStopper | null
    you: InsightStopper | null
    person: InsightStopper | null
    none: InsightStopper | null
  }
  names: { agent: string | null; person: string | null; you: string | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightMadeIcon {
  sky: string
  color: string
  look: string
  pose: string
}

export interface InsightAppPage {
  id: string
  web: string
  phone: string | null
  may: string | null
  label: string
}

export interface InsightAppShell {
  headline: string
  tone: string
  icon: string
  icons: string[]
  defaultIcon: string
  phoneIcon: string
  made: {
    skies: string[]
    expressions: string[]
    poses: string[]
    faces: string[]
    accessories: string[]
    looks: string[]
    default: InsightMadeIcon
    count: number
    first: InsightMadeIcon | null
    last: InsightMadeIcon | null
  }
  madeId: string
  parsed: InsightMadeIcon | null
  leaningAccessory: InsightMadeIcon | null
  facingAccessory: boolean
  bad: {
    prefix: InsightMadeIcon | null
    sky: InsightMadeIcon | null
    look: InsightMadeIcon | null
    extra: InsightMadeIcon | null
  }
  names: { night: string; phone: string }
  pages: InsightAppPage[]
  page: InsightAppPage | null
  missing: InsightAppPage | null
  app: { yes: boolean; no: boolean }
  paths: {
    agent: string | null
    channel: string | null
    missingAgent: string | null
    plain: string | null
    none: string | null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightBillingLine {
  key: string
  plan: string | null
}

export interface InsightBillingRoom {
  key: string
  people: number | null
  files: string | null
}

export interface InsightPlanOffer {
  key: string
  name: string
  price: string | null
  people: number | null
}

export interface InsightBillingPlans {
  headline: string
  tone: string
  icon: string
  holds: string[]
  periods: string[]
  standing: {
    active: boolean
    none: boolean
    held: boolean
    payment: string | null
    unknown: string | null
    activeHold: string | null
  }
  move: string[]
  paid: {
    isPaid: boolean
    plan: string | null
    period: string | null
    search: Record<string, unknown>
    nothing: Record<string, unknown>
    notPaid: boolean
  }
  line: {
    on: InsightBillingLine
    month: InsightBillingLine
    year: InsightBillingLine
    plan: InsightBillingLine
  }
  room: {
    both: InsightBillingRoom | null
    own: InsightBillingRoom | null
    none: InsightBillingRoom | null
    people: InsightBillingRoom | null
  }
  computer: { on: string; startingTold: string; starting: string }
  held: { turnedOn: boolean; after: string[]; silently: boolean; none: string[]; firstLook: boolean }
  offer: InsightPlanOffer | null
  alone: InsightPlanOffer | null
  discount: { percent: number; months: number; price: string } | null
  none: InsightPlanOffer | null
  lineText: string
  summary: { key: string; value: string }[]
}

export interface InsightChartSeries {
  name: string
  values: number[]
}

export interface InsightChart {
  kind: string
  title: string
  labels: string[]
  series: InsightChartSeries[]
  unit: string | null
  stacked: boolean
  vertical: boolean
}

export interface InsightBarSegment {
  series: number
  value: number
  from: number
  to: number
  end: boolean
}

export interface InsightChartTable {
  header: string[]
  rows: string[][]
}

export interface InsightCodeToken {
  kind: string
  text: string
}

export interface InsightFencedBlocks {
  headline: string
  tone: string
  icon: string
  maxPoints: number
  maxSeries: number
  chart: InsightChart
  bars: InsightBarSegment[][]
  point: string
  shares: number[]
  table: InsightChartTable
  value: { percent: string; money: string; ms: string; plain: string }
  number: { value: number | null; delta: string | null; unit: string | null }
  code: {
    label: string
    unknown: string
    path: string
    noPath: string
    json: string
    isJson: boolean
    lines: InsightCodeToken[][]
    diff: InsightCodeToken[]
    removed: InsightCodeToken[]
    plain: InsightCodeToken[][]
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightBlockEvent {
  type: string
  height: number | null
  used: boolean | null
  state: Record<string, unknown> | null
  name: string | null
  options: string[] | null
  text: string | null
  label: string | null
  ready: boolean | null
  hint: string | null
  message: string | null
}

export interface InsightPollTally {
  option: number
  label: string
  voters: string[]
  share: number
}

export interface InsightLiveBlocks {
  headline: string
  tone: string
  icon: string
  viewport: string
  settle: number
  events: {
    ready: InsightBlockEvent | null
    height: InsightBlockEvent | null
    draft: InsightBlockEvent | null
    draw: InsightBlockEvent | null
    foreign: InsightBlockEvent | null
    notJson: boolean
    drawUnused: boolean
  }
  poll: {
    options: string[]
    tallies: InsightPollTally[]
    answered: number
    open: boolean
    closed: boolean
    toggled: number[]
    multiple: number[]
    removed: number[]
  }
  state: {
    changes: Record<string, unknown> | null
    same: Record<string, unknown> | null
    page: Record<string, unknown>
    changesKeys: string[]
    pageKeys: string[]
  }
  backoff: {
    step0: number
    step4: number
    capped: number
    delay: number
    hinted: number
    reason: string
    parsed: number | null
    none: number | null
    healthy: number
  }
  boot: { script: string; escaped: boolean }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightArtifactRef {
  id: string
  kind: string
  version: number | null
  deleted: boolean
}

export interface InsightArtifactPatchLine {
  kind: string
  text: string
  old: number | null
  new: number | null
}

export interface InsightArtifactSideCell {
  n: number
  text: string
  kind: string
}

export interface InsightArtifactSideRow {
  hunk: string | null
  left: InsightArtifactSideCell | null
  right: InsightArtifactSideCell | null
}

export interface InsightArtifacts {
  headline: string
  tone: string
  icon: string
  kinds: string[]
  cards: string[]
  icons: { kind: string; icon: string }[]
  shown: { files: number; videos: number }
  text: { document: string | null; file: string | null; table: string | null }
  shownFiles: { five: number; six: number; seven: number }
  refs: InsightArtifactRef[]
  patch: {
    counts: { added: number; removed: number }
    lines: InsightArtifactPatchLine[]
    side: InsightArtifactSideRow[]
  }
  csv: string
  sorted: string[]
  descending: string[]
  names: { document: string; table: string; file: string; empty: string }
  start: string
  preview: string[]
  delimited: string[][]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightApprovalPlace {
  id: string
  position: number
  count: number
  waitsOn: string | null
  waitsOnAt: number | null
  freeSince: number | null
}

export interface InsightApprovalDigestRow {
  id: string
  title: string
  agentId: string
  count: number
  detail: string
}

export interface InsightApprovalCard {
  headline: string
  tone: string
  icon: string
  reasonMax: number
  timing: { running: number; stale: number; digestRows: number }
  card: string[]
  scope: { ids: string[]; waiting: number; blocked: number }
  byAgent: { agentId: string; ids: string[] }[]
  deadline: number | null
  cards: string[][]
  line: InsightApprovalPlace[]
  ownWords: { why: string | null; origin: string | null }
  always: string[]
  alwaysAlso: string[]
  runs: string[][]
  runKeys: string[]
  digest: {
    routine: string[]
    rows: InsightApprovalDigestRow[]
    hidden: number
    folds: boolean
  }
  phases: { waiting: string; queued: string; running: string; ahead: string; late: string; cancelled: string }
  ahead: { asking: string | null; scheduled: string | null; lapsed: string | null; unapproved: string | null }
  statuses: { done: string | null; queued: string | null; waiting: string | null }
  escaped: { late: string; open: string }
  words: { third: string | null }
  lineText: string
  summary: { key: string; value: string }[]
}

export interface InsightTaskRow {
  id: string
  state: string
  section: string
  held: boolean
}

export interface InsightTaskAgentRow {
  id: string
  here: boolean
}

export interface InsightTaskAgent {
  rows: InsightTaskAgentRow[]
  working: number
  waiting: number
  you: number
  stoppable: string[]
}

export interface InsightTaskBadge {
  count: number
  mark: string
  waiting: number | null
  room: number
}

export interface InsightTaskHrefs {
  chat: string | null
  handoff: string | null
  background: string | null
  agentTasks: string
  plain: string
}

export interface InsightTaskWords {
  who: string | null
  place: string | null
}

export interface InsightTaskManager {
  headline: string
  tone: string
  icon: string
  states: string[]
  rowStates: string[]
  sections: string[]
  rows: InsightTaskRow[]
  grouped: { you: string[]; working: string[]; later: string[] }
  agent: InsightTaskAgent
  badge: InsightTaskBadge
  busy: string[]
  hrefs: InsightTaskHrefs
  words: {
    routine: InsightTaskWords
    person: InsightTaskWords
    agent: InsightTaskWords
    asked: string | null
    mine: string | null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightImportAgent {
  id: string
  name: string
  role: string
  handle: string | null
  wanted: string | null
  status: string
  reason: string | null
  asks: string | null
  free: boolean
  on: boolean
}

export interface InsightImportGroup {
  kind: string
  coming: number
  total: number
  free: string[]
  on: boolean
}

export interface InsightImportLanding {
  href: string
  how: string
}

export interface InsightImportPhone {
  headline: string
  tone: string
  icon: string
  kinds: string[]
  consts: { maxBytes: number; textMaxBytes: number }
  picks: { read: boolean[]; archive: boolean; archives: boolean }
  agents: InsightImportAgent[]
  groups: InsightImportGroup[]
  caps: { pasted: number; manifest: number; plain: number }
  secrets: { env: boolean; ssh: boolean; key: boolean; note: boolean }
  arrived: string[]
  landing: {
    single: InsightImportLanding | null
    many: InsightImportLanding | null
    left: InsightImportLanding | null
  }
  counts: { done: number; total: number; partial: boolean; capped: number }
  paste: { link: string | null; text: string | null; blank: string | null }
  hrefs: { connection: string | null; file: string | null; model: string | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPixelStrips {
  headline: string
  tone: string
  icon: string
  consts: { trailCell: number; stripRows: number; monthCell: number; monthRows: number }
  gradients: { name: string; top: string; bottom: string }[]
  tones: { rose: string[]; roseDeep: string[]; sky: string[]; spriteSky: string; spriteRose: string }
  strip: { width: number; runs: InsightCellRun[]; cells: number; mark: InsightCellRun[]; markCells: number }
  month: { now: { days: number; today: number }; width: number; runs: InsightCellRun[]; cells: number }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCellRun {
  color: string
  cells: [number, number][]
}

export interface InsightMissionTrack {
  headline: string
  tone: string
  icon: string
  cells: string[]
  openStates: string[]
  track: { items: string[]; counted: string[]; single: string | null; dropped: string | null }
  progress: { items: [number, number]; counted: [number, number] }
  mission: {
    active: boolean
    done: boolean
    waiting: number
    noAct: number
    cards: { reviews: string[]; decisions: string[] }
    taken: string[]
    recommended: string | null
    notRecommended: string | null
    rows: string[]
    computer: { on: string; cloud: string; off: string }
  }
  sessions: { live: string[]; minutes: number | null; hours: number | null; noHours: number | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPickerSections {
  headline: string
  tone: string
  icon: string
  searchFrom: number
  liveUpTo: number
  connectors: string
  levels: string[]
  levelIcons: { level: string; icon: string }[]
  options: InsightPickOption[]
  sections: { key: string; title: string | null; keys: string[] }[]
  text: { a: string; b: string }
  filter: { ada: string[]; keyword: string[]; none: number; visible: number; visibleQuery: string[] }
  toggle: { on: string[]; off: string[]; picked: boolean; unpicked: boolean }
  levelsInfo: {
    read: string | null
    unknown: string | null
    noneIcon: string
    readIcon: string
    writeIcon: string
  }
  hrefs: { root: string; category: string }
  picks: { index: number | null; missing: number | null; keys: string[] }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPickOption {
  key: string
  label: string
  sub: string | null
  section: string | null
  depth: number | null
  disabled: boolean
  value: string | null
}

export interface InsightSignInSteps {
  headline: string
  tone: string
  icon: string
  steps: string[]
  paths: { step: string; path: string }[]
  starts: string[]
  step: { password: string | null; unknown: string | null; path: string }
  href: InsightSignInHref
  plain: InsightSignInHref
  depth: { two: number; zero: number; word: number; none: number; array: number }
  ids: { one: string; two: string; zero: string }
  flow: {
    start: string
    access: string | null
    email: string
    password: boolean | null
    providers: string[] | null
  }
  arrive: { general: string | null; none: string | null }
  setup: { solo: string[]; people: string[]; shared: string[] }
  threads: { working: string[]; ask: boolean; noneAsk: boolean; prompt: string; one: string; none: string }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSignInHref {
  pathname: string
  params: Record<string, string>
}

export interface InsightTeamLines {
  headline: string
  tone: string
  icon: string
  sections: string[]
  kinds: string[]
  waiting: InsightTeamLine[]
  working: InsightTeamLine[]
  free: InsightTeamLine[]
  freeNoOffline: string[]
  busy: { agents: string[]; channels: string[] }
  ago: { now: string; minutes: string; hours: string; days: string; units: string[] }
  spend: { money: InsightSpend; percent: InsightSpend; noBudget: InsightSpend }
  canUse: { key: string; label: string; app: boolean }[]
  canUseAll: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightTeamLine {
  agentId: string
  agentName: string
  work: { key: string; kind: string; what: string | null; since: number } | null
  approval: { id: string; title: string; createdAt: number } | null
  waitingCount: number
  at: number | null
  preview: string | null
  computer: string | null
  state: string
}

export interface InsightSpend {
  kind: string
  spentUsd?: number
  budgetUsd?: number
  percent?: number
  fraction: number
}

export interface InsightChatsArrange {
  headline: string
  tone: string
  icon: string
  parts: string[]
  last: string
  default: InsightHomeLayout
  parsed: {
    layout: InsightHomeLayout
    bad: InsightHomeLayout
    moved: InsightHomeLayout
    shownAgain: InsightHomeLayout
    onlyHidden: InsightHomeLayout
    serialized: string | null
    defaultSerialized: string | null
    isDefault: boolean
  }
  shows: { recent: boolean; widgets: boolean; other: boolean }
  chats: {
    first: InsightChatTarget | null
    pushed: InsightChatTarget | null
    same: boolean
    key: string | null
    href: InsightChatTarget | null
    handoff: InsightChatTarget | null
    handoffOff: InsightChatTarget | null
    pushedOff: InsightChatTarget | null
  }
  handoffs: {
    toPush: InsightHandoff | null
    toSplit: InsightHandoff | null
    none: string | null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightHomeLayout {
  order: string[]
  hidden: string[]
  field: boolean
}

export interface InsightChatTarget {
  channelId: string
  threadId: string | null
}

export interface InsightHandoff {
  kind: string
  chat: InsightChatTarget
}

export interface InsightAuthInvites {
  headline: string
  tone: string
  icon: string
  steps: string[]
  tokens: { good: boolean; short: boolean; spaced: boolean }
  signUp: {
    pendingSignUp: InsightInviteTarget | null
    signedIn: InsightInviteTarget | null
    signedOut: InsightInviteTarget | null
    noAccess: InsightInviteTarget | null
  }
  invites: {
    email: InsightStoredInvite | null
    link: InsightStoredInvite | null
    none: InsightStoredInvite | null
    bad: InsightStoredInvite | null
    afterEmail: InsightAfterSignIn | null
    afterLink: InsightAfterSignIn | null
  }
  purpose: {
    link: { key: string; org: string } | null
    join: { key: string; org: string } | null
    closed: string | null
    none: string | null
  }
  bold: { text: string; bold: boolean }[]
  whereTo: { own: string; cloud: string; already: string }
  ask: {
    email: [number, number]
    you: [number, number]
    actionEmail: string | null
    actionYou: string | null
  }
  asked: {
    stored: string
    read: { token: string; key: string; name: string; email: string; org: string; server: string } | null
    bad: string | null
  }
  answers: {
    joined: InsightAskAnswer | null
    pending: InsightAskAnswer | null
    denied: InsightAskAnswer | null
    ended: InsightAskAnswer | null
  }
  resumes: { signIn: boolean; other: boolean }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightInviteTarget {
  kind: string
  email?: string | null
  access?: string | null
}

export interface InsightStoredInvite {
  token: string
  kind: string
  mail: string | null
}

export interface InsightAfterSignIn {
  kind: string
  token?: string | null
  mail?: string | null
  path?: string | null
}

export interface InsightAskAnswer {
  state: string
  orgId?: string | null
  reason?: string | null
}

export interface InsightWaitingNow {
  headline: string
  tone: string
  icon: string
  kinds: string[]
  icons: { kind: string; icon: string }[]
  items: InsightWaitingItem[]
  count: number
  stack: { first: InsightWaitingItem | null; rest: number; stacked: boolean; faces: string[] }
  words: { approvalVerb: string; questionChip: string; missionIcon: string }
  threads: string[]
  ended: string[]
  finished: InsightFinishedItem[]
  inbox: InsightFinishedItem[]
  latest: InsightFinishedItem | null
  dismissed: string | null
  kept: number
  greeting: { kind: string; finished: InsightFinishedItem | null; working: number | null }
  fresh: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWaitingItem {
  key: string
  kind: string
  agentId: string | null
  title: string
  createdAt: number | null
  expiresAt: number | null
  weight: number
  href: string | null
  threadId: string | null
  missionId: string | null
}

export interface InsightFinishedItem {
  key: string
  agentId: string
  kind: string
  what: string | null
  at: number
  href: string | null
}

export interface InsightChatPeek {
  headline: string
  tone: string
  icon: string
  consts: {
    size: number
    at: number
    rearm: number
    rise: number
    step: number
    gap: number
    overEnd: number
    max: number
    toolbarTop: number
  }
  field: { left: number; right: number; flatLeft: number; flatRight: number }
  pull: {
    past: number
    above: number
    rest: boolean
    moving: boolean
    dragging: number
    released: number
    movingKeyboard: number
  }
  arms: { at: boolean; before: boolean; held: boolean; loose: boolean }
  poses: { up: InsightPeekPose; half: InsightPeekPose; down: InsightPeekPose; reduced: InsightPeekPose }
  who: { dm: string | null; last: string | null; peopleOnly: string | null }
  team: {
    peekers: string[]
    row: { id: string; rank: number }[]
    width5: number
    width1: number
    width0: number
    floor: number
    floorToolbar: number
    wide: { left: number; right: number; faces: number }
    narrow: { left: number; right: number; faces: number }
    middle: InsightPeekPose
    outer: InsightPeekPose
    reduced: InsightPeekPose
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPeekPose {
  y: number
  opacity: number
}

export interface InsightToolReview {
  headline: string
  tone: string
  icon: string
  steps: {
    catalog: string[]
    address: string[]
    keys: { step: string; key: string }[]
    new: string
    existing: string
    connectAdmin: string
    connectViewer: string
    reviewAdmin: string
    reviewViewer: string
    key: string
    unknown: string
  }
  targets: { server: string; catalog: string; loading: string; none: string }
  levels: {
    read: string[]
    sensitive: string[]
    usual: string[]
    sensitiveChoices: string[]
    fewer: string[]
  }
  tools: InsightReviewTool[]
  pending: number
  state: {
    empty: number
    chosen: string
    waitingBefore: boolean
    waitingAfter: boolean
    confirmedLevel: string | null
    accepted: string[]
    again: number
    levelsKept: number
  }
  subjects: { subject: string; label: string; tools: string[]; hits: { name: string; tech: boolean }[] }[]
  subjectsAll: number
  waiting: { all: { name: string; tech: boolean }[]; technical: { name: string; tech: boolean }[] }
  href: { pathname: string; params: Record<string, string> }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightReviewTool {
  name: string
  label: string
  subject: string
  level: string
  suggested: string
  sensitive: boolean
  pending: boolean
  levels: string[] | null
}

export interface InsightLiveRoutes {
  headline: string
  tone: string
  icon: string
  screens: { kind: string; screen: string }[]
  made: string[]
  icons: { kind: string; icon: string }[]
  symbols: { kind: string; symbol: string }[]
  slideScreens: { key: string; screen: string }[]
  tools: { tool: string; symbol: string }[]
  kind: { slides: string | null; unknown: string | null; opens: boolean; closed: boolean }
  routes: {
    live: InsightLiveRoute
    anchored: InsightLiveRoute
    here: InsightLiveRoute
    slide: InsightLiveRoute
    showAt: InsightLiveRoute
    showFollow: InsightLiveRoute
    text: InsightLiveRoute
    shape: InsightLiveRoute
    layoutAt: InsightLiveRoute
    layoutSlide: InsightLiveRoute
  }
  marks: {
    talkImage: string
    talkVideo: string
    talkPdf: string
    talkSlides: string
    tool: string
    unknownTool: string | null
    screen: string
    icon: string
    symbol: string
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveRoute {
  pathname: string
  params: Record<string, string>
}

export interface InsightLiveRoom {
  headline: string
  tone: string
  icon: string
  statuses: {
    opening: string
    offlineLoading: string
    saved: string
    saving: string
    offline: string
    kept: string
    readOnly: string
  }
  words: string[]
  closed: { open: string | null; signedOut: string | null; broken: string | null; missing: string | null }
  kinds: string[]
  activity: { full: string; short: string }
  range: { one: string | null; many: string | null; none: string | null }
  wheres: {
    activity: InsightLiveWhere
    range: InsightLiveWhere
    slide: InsightLiveWhere
    shapes: InsightLiveWhere
    editing: InsightLiveWhere
    viewing: InsightLiveWhere
  }
  here: { shown: InsightLivePeer[]; more: number; groups: { key: string; peers: InsightLivePeer[] }[]; room: number }
  office: { sheets: string; ods: string; csv: string; deck: string; word: string; bad: string }
  officeKinds: string[]
  dots: { shader: number; red: InsightRgba; short: InsightRgba; alpha: InsightRgba; plain: InsightRgba; bad: InsightRgba }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveWhere {
  kind: string
  key?: string
  label?: string
  editing?: boolean
  n?: number
  count?: number
}

export interface InsightLivePeer {
  name: string
  own: boolean
  editing: boolean
}

export interface InsightRgba {
  r: number
  g: number
  b: number
  a: number
}

export interface InsightDocEdit {
  headline: string
  tone: string
  icon: string
  styles: string[]
  runs: {
    text: string
    slice: string
    bold: boolean
    marks: { name: string; kind: string }[]
    hasBold: boolean
    hasItalic: boolean
    added: { name: string; kind: string }[]
    removed: string[]
    hashed: string
  }
  diff: {
    append: InsightTextDiff | null
    middle: InsightTextDiff | null
    same: number | null
    caretBefore: number | null
    caretInside: number | null
    caretAfter: number | null
  }
  blocks: {
    list: InsightDocEditBlock[]
    picture: InsightDocEditBlock
    quote: InsightDocEditBlock
    heading: InsightDocEditBlock
    code: InsightDocEditBlock
    bullet: InsightDocEditBlock
    unquote: InsightDocEditBlock
    numbers: { id: string; number: number }[]
  }
  ask: {
    selection: { label: string; block: string; text: string | null } | null
    whole: string | null
    nobody: string | null
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightTextDiff {
  at: number
  remove: number
  insert: string
}

export interface InsightDocEditBlock {
  id: string | null
  style: string | null
  editable: boolean
  text: string
}

export interface InsightPresence {
  headline: string
  tone: string
  icon: string
  availability: { choice: string; presence: string }[]
  readBack: string[]
  suggestions: { key: string; emoji: string; until: string; availability: string }[]
  until: {
    never: number | null
    m30: number | null
    h1: number | null
    h2: number | null
    h4: number | null
    today: number | null
    week: number | null
  }
  draft: { availability: string; emoji: string | null; text: string; until: string | null }
  suggestion: boolean
  other: boolean
  text: { emoji: string; plain: string }
  faces: {
    busy: string
    held: string
    out: string
    waiting: string
    working: string
    free: string
    runKeeps: string
    noAi: string
    noAiFlag: boolean
  }
  why: { out: string | null; offline: string | null; noAi: string | null; work: string | null; off: boolean }
  lines: { work: string | null; line: string | null; why: string | null; none: string | null }
  live: { future: boolean; past: boolean; never: boolean }
  words: { online: string; idle: string; waiting: string }
  notices: { outOfOffice: boolean; budget: boolean; other: boolean }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDeviceNotices {
  headline: string
  tone: string
  icon: string
  notices: {
    join: InsightDeviceNotice | null
    tool: InsightDeviceNotice | null
    folder: InsightDeviceNotice | null
    none: InsightDeviceNotice | null
    known: boolean
    other: boolean
  }
  waits: {
    waiting: InsightDeviceWait | null
    back: InsightDeviceWait | null
    other: InsightDeviceWait | null
  }
  hrefs: { phone: string; machine: string; bad: string }
  devices: {
    foundPhone: string | null
    foundComputer: string | null
    hosts: string[]
    hand: string | null
    only: string | null
    up: boolean
    down: boolean
  }
  stages: { android: string[]; iphone: number[] }
  steps: string[]
  connect: { app: string | null; server: string | null; other: string | null; none: string | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDeviceNotice {
  kind: string
  requestId: string | null
  phoneId: string | null
  machineId: string | null
  device: string
  forUserId: string | null
  doing: string | null
  tool: string | null
  path: string | null
}

export interface InsightDeviceWait {
  runId: string | null
  device: string
  host: string | null
  reason: string | null
  lastSeenAt: string | null
  over: boolean
}

export interface InsightSheetEdit {
  headline: string
  tone: string
  icon: string
  problems: Record<string, { key: string; params: Record<string, string> }>
  reference: { afterParen: boolean; afterPlus: boolean; afterCell: boolean; notFormula: boolean }
  insert: { text: string; caret: number; swapped: string; swappedCaret: number }
  keys: string[]
  labels: {
    A: string
    Z: string
    AA: string
    AAA: string
    bad: string
    index: number | null
    indexBad: number | null
    cell: string
    cellFar: string
    box: string
    column: string
    row: string
  }
  quotes: { plain: string; spaced: string; apostrophe: string; cell: string; r1c1: string }
  merges: { at: InsightGridBox | null; none: InsightGridBox | null; span: InsightGridBox; grown: InsightGridBox }
  segments: number[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightGridBox {
  r1: number
  c1: number
  r2: number
  c2: number
}

export interface InsightTeamBoard {
  headline: string
  tone: string
  icon: string
  views: string[]
  sections: { key: string; title: string | null; lead: string | null; backup: string | null; agents: string[] }[]
  chart: { key: string; title: string | null; agents: string[] }[]
  map: { key: string; title: string | null; agents: string[] }[]
  rows: { name: string; depth: number }[]
  lines: { top: boolean; middle: boolean; last: boolean; gone: boolean }
  rightHand: { views: number; none: string }
  columns: { person: string | null; role: string | null; agents: string[] }[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDashboardKinds {
  headline: string
  tone: string
  icon: string
  note: { text: string; none: string }
  snap: { tall: number; short: number; none: number }
  mosaic: ({ wide: string } | { left: string[]; right: string[] })[]
  rank: number[]
  funnel: { label: string; value: number; kept: number; lost: number; went: number | null }[]
  parts: { label: string; value: number; share: number; pct: number }[]
  densities: { parts: number[]; days: number[] }
  grid: {
    weeks: number
    cells: { week: number; day: number; level: number; value: number; today: boolean }[]
    months: { week: number; month: number }[]
  }
  narrow: { weeks: number; cells: number }
  fit: number
  ticks: { ok: string; slow: string; down: string }
  sizes: { two: number; three: number; four: number; half: number; wide: number }
  parsed: { day: number | null; bad: number | null }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentEdit {
  headline: string
  tone: string
  icon: string
  colors: string[]
  eyes: string[]
  accessories: string[]
  looks: {
    fallback: InsightAgentLook
    preset: InsightAgentLook
    custom: string | null
    bad: string | null
    same: boolean
    shuffled: InsightAgentLook
  }
  fields: { admin: string[]; owner: string[]; viewer: string[] }
  changes: {
    name: string | null
    handle: string | null
    role: string | null
    instructions: string | null
    look: InsightAgentLook | null
    consultable: boolean | null
  } | null
  handles: { ok: string | null; empty: string | null; format: string | null; taken: string | null }
  steps: {
    blocked: boolean[]
    first: string | null
    ready: string | null
    next: string | null
    reviewNext: string | null
    position: { step: number; total: number } | null
    backwards: { step: number; total: number } | null
    href: string
  }
  depth: number
  importMarks: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentLook {
  color: string
  eyes: string
  accessory: string
}

export interface InsightColorPick {
  headline: string
  tone: string
  icon: string
  colors: {
    red: InsightColor
    green: InsightColor
    blue: InsightColor
    gray: InsightColor
  }
  parsed: { sharp: string | null; bare: string | null; bad: string | null }
  mix: { half: string; quarter: string }
  luminance: { white: number; black: number; red: number }
  tiles: {
    red: InsightColorTones
    blue: InsightColorTones
    white: InsightColorTones
    redReadable: boolean
    whiteReadable: boolean
  }
  roundTrip: { red: string; green: string }
  steps: { bottom: number; top: number; step: number }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightColor {
  hex: string
  hsv: { h: number; s: number; v: number }
  hsl?: { h: number; s: number; l: number }
  luminance?: number
}

export interface InsightColorTones {
  top: string
  bottom: string
}

export interface InsightAccountForm {
  headline: string
  tone: string
  icon: string
  handles: {
    normalized: string
    valid: boolean
    short: boolean
    long: boolean
    spaced: boolean
  }
  problems: { ok: string | null; empty: string | null; bad: string | null }
  changes: {
    name: string | null
    handle: string | null
    timezone: string | null
    timezoneChanged: boolean
  }
  errors: { invalid: string | null; taken: string | null; agent: string | null; other: string | null }
  photos: {
    jpeg: string
    png: string
    webp: string
    typed: string
    fallback: string
    max: number
  }
  issues: number
  places: Record<string, string>
  withPlace: string
  channel: string | null
  start: { channel: string | null; last: string | null; newest: string | null; home: string | null }
  conversations: string[]
  workspaces: { others: number; servers: number }
  referrals: { yes: boolean; empty: boolean; none: boolean }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightConstellation {
  headline: string
  tone: string
  icon: string
  memory: InsightStarMap
  wiki: InsightStarMap
  pages: InsightStarMap
  mostLinked: string | null
  links: Record<string, number>
  outOf: string[]
  strongest: { stars: number; links: number }
  fit: { id: string; x: number; y: number }[]
  around: { stars: number; links: number }
  named: string[]
  world: { one: number; hundred: number }
  pixels: { x: number; y: number }[]
  ring: { x: number; y: number }[]
  frame: { zoom: number; center: { x: number; y: number } }
  sprites: { star: number; memory: number; agent: number }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightStarMap {
  stars: {
    id: string
    kind: string
    title: string
    agentId: string | null
    folder: string | null
    weight: number
  }[]
  links: { from: string; to: string; recent: boolean }[]
}

export interface InsightWiki {
  headline: string
  tone: string
  icon: string
  home: {
    pinned: string[]
    recent: string[]
    folders: { name: string; path: string; count: number }[]
    pages: string[]
  }
  folder: { folders: { name: string; path: string; count: number }[]; pages: string[] }
  search: string[]
  suggest: string[]
  runs: { kind: string; text?: string; title?: string; label?: string }[]
  token: { title: string; label: string }
  slug: { ok: boolean; bad: boolean; decoded: string | null; refused: string | null }
  folders: string[]
  recents: Record<string, string[]>
  continueWith: string[]
  withoutTitle: string
  count: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightReminders {
  headline: string
  tone: string
  icon: string
  presets: { preset: string; at: number; day: number }[]
  offered: boolean[]
  step: { hour: number; minute: number }
  stepBack: { hour: number; minute: number }
  days: number[]
  firstDay: number
  default: { offset: number; time: { hour: number; minute: number } }
  tomorrow: number
  checks: { ok: string; past: string; tooFar: string }
  iso: string
  clock: string
  errors: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDockPlaces {
  headline: string
  tone: string
  icon: string
  dock: string[]
  menu: string[]
  sheets: string[]
  hrefs: { section: string; href: string }[]
  labels: { section: string; key: string }[]
  titles: { section: string; key: string }[]
  section: { sheet: string; preview: string; route: string; groups: string[] }
  path: string
  withPath: string
  objectPath: string
  conversation: { channelId: string; threadId: string | null } | null
  objectConversation: { channelId: string; threadId: string | null } | null
  route: { channelId: string; threadId: string | null } | null
  places: {
    here: { kind: string; path?: string; push?: boolean; section?: string }
    another: { kind: string; path?: string; push?: boolean; section?: string }
    docked: { kind: string; path?: string; push?: boolean; section?: string }
    tab: { kind: string; path?: string; push?: boolean; section?: string }
    grouped: boolean
    inside: { kind: string }
  }
  same: boolean
  roots: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightMemberInvites {
  headline: string
  tone: string
  icon: string
  ordered: string[]
  focused: string[]
  actions: { mine: string[]; other: string[]; none: string[] }
  inviters: string[]
  pending: number
  listed: number[]
  roles: string[]
  ownerRoles: string[]
  words: string[]
  noEmail: string[]
  addresses: { email: string; valid: boolean }[]
  states: string[]
  left: number
  link: string | null
  agent: boolean
  typed: [string, string]
  typedKeep: [string, string]
  channels: { general: string | null; others: string[] }
  refusal: string | null
  refusals: string[][]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightScreenViewport {
  headline: string
  tone: string
  icon: string
  desk: { w: number; h: number }
  fit: number
  control: number
  bound: { left: { x: number; y: number }; far: { x: number; y: number } }
  look: { x: number; y: number }
  zoom: { x: number; y: number }
  desktop: { x: number; y: number }
  gain: { aim: number; travel: number }
  drag: { camera: { x: number; y: number }; left: number }
  edge: { at: boolean; inside: boolean }
  follow: { x: number; y: number }
  kept: { s: number; camera: { x: number; y: number } }
  press: { touch: string; pressed: boolean; act: string | null }
  tap: { tapAt: number | null; act: string | null }
  release: { touch: string; act: string | null }
  wheel: number
  tapMs: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCodeSessions {
  headline: string
  tone: string
  icon: string
  groups: { repo: string; local: boolean; sessions: number; newest: string }[]
  state: { waiting: string; pr: number | null; waits: boolean }
  stats: { words: string | null; none: string | null }
  letters: string[]
  split: { named: { name: string; dir: string }; plain: { name: string; dir: string } }
  folders: {
    top: { folders: { name: string; path: string; count: number }[]; files: string[] }
    src: { folders: { name: string; path: string; count: number }[]; files: string[] }
  }
  branch: string
  local: { yes: boolean; no: boolean; empty: boolean }
  hrefs: {
    chat: string
    code: string
    people: string
    terminal: string
    folder: string
    file: string
    base: string
    uncommitted: string
    commit: string
  }
  list: string
  new: string
  where: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceGesture {
  headline: string
  tone: string
  icon: string
  prepare: { ios: boolean; android: boolean; ready: boolean }
  levels: { silence: number; loud: number; none: number }
  peaks: number[]
  played: { count: number; start: number }
  handle: { start: number; end: number }
  room: { left: number; width: number }
  wave: { start: number; middle: number; end: number }
  slide: { cancel: string | null; lock: string | null; none: string | null }
  clock: { near: number | null; far: number | null; over: number | null }
  speed: { next: number; last: number; kept: number }
  retry: number[]
  verdict: { ok: string; slow: string; gone: string }
  fields: { key: string; value: string }[]
  handles: { cell: number; pitch: number; handle: number }
  limits: { max: number; countdown: number; min: number }
  speeds: number[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightIssueBoard {
  headline: string
  tone: string
  icon: string
  states: { id: string; state: string; row: string | null }[]
  title: string
  filters: string[]
  passes: { open: boolean; mine: boolean; agents: boolean; done: boolean }
  sections: {
    stage: string
    count: number
    showColumns: boolean
    groups: { column: string | null; items: number[] }[]
  }[]
  tasks: { key: string; items: number }[]
  order: string[]
  choices: { stage: string; columns: number }[]
  criteria: number[] | null
  pr: string | null
  step: string | null
  minutes: number
  late: boolean
  due: { today: string | null; tomorrow: string | null; friday: string | null; nextWeek: string | null }
  number: number | null
  badNumber: number | null
  stages: string[]
  dueChoices: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVideoControls {
  headline: string
  tone: string
  icon: string
  taps: { phase: string; shown: boolean; tap: string }[]
  rest: boolean
  restsHeld: boolean
  resumes: string
  first: string
  time: string
  short: string
  steady: string
  parts: { viewer: boolean[]; tile: boolean[]; narrow: boolean[] }
  unit: { half: number; high: number; bad: number }
  track: { start: number; half: number; short: number }
  knob: number
  moment: number
  fraction: number
  scrub: { soon: boolean; later: boolean; same: boolean }
  step: { forward: number; back: number }
  resume: { middle: number; nearEnd: number; ended: number }
  second: { whole: number; changed: number | null; same: number | null }
  rests: { bar: number; ended: number; scrub: number }
  knobSize: number
  stepSize: number
  every: number
  slack: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDashboardBoard {
  headline: string
  tone: string
  icon: string
  notices: string[]
  rowSizes: number[]
  order: string[]
  moved: string[]
  place: { at: number; count: number }
  changed: boolean
  menu: string[]
  thumb: { x: number; y: number; w: number; h: number; agent: string } | null
  dither: number
  pixels: number[]
  numbers: string[]
  units: string[]
  tip: string
  bars: { every: number; values: boolean }
  narrow: { every: number; values: boolean }
  goal: number
  home: string | null
  key: string
  phase: string
  action: string
  title: string | null
  agents: number
  searchFrom: number
  phases: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightYouSky {
  headline: string
  tone: string
  icon: string
  reach: number
  armed: { at: boolean; under: boolean }
  opens: { armed: boolean; short: boolean; flick: boolean }
  push: boolean
  dens: { first: number; full: number }
  progress: number
  forming: { logo: number; photo: number; armed: number }
  noise: number
  cell: number
  pulling: { reach: number; dens: number; logo: number; photo: number; markOn: number; markX: number }
  opening: { reach: number; dens: number; logo: number; photo: number; markOn: number }
  reduced: { reach: number; dens: number; opacity: number }
  height: number
  shift: number
  geometry: { frame: number[]; logo: number[]; cut: number[]; photo: number[]; cells: number }
  field: { solid: number; past: number; clearing: number }
  start: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightChatRows {
  headline: string
  tone: string
  icon: string
  insets: { left: number; bubbles: number[]; quiet: number; bare: number }
  text: { name: number[]; time: number[]; code: number[]; cell: number[] }
  grouped: boolean
  apart: boolean
  key: string
  alone: boolean
  plain: boolean
  pills: { reaction: string; emoji: string; people: number; agents: number; mine: boolean }[]
  emoji: string
  name: string
  pins: { id: string; thread: string | null; pinned: number; created: number }[]
  target: { kind: string; id: string; thread?: string | null }
  slash: { command: string; arg: string } | null
  title: string
  widths: number[]
  hidden: boolean[]
  mark: string[]
  window: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSettingsBoard {
  headline: string
  tone: string
  icon: string
  sections: string[]
  groups: { group: string; label: string; sections: string[] }[]
  count: number
  access: { general: boolean; members: boolean }
  row: { group: string | null; icon: string | null; href: string | null; short: string | null }
  personal: {
    short: string[]
    shared: string[]
    host: string | null
    main: string[]
    advanced: string[]
    ai: string[]
  }
  values: { key: string; value: string }[]
  missing: string[]
  idea: string
  leave: { kind: string | null; value?: string }
  name: string
  text: string
  groupsCount: number
  sectionsCount: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightRoutineBoard {
  headline: string
  tone: string
  icon: string
  counts: { all: number; active: number; paused: number; event: number }
  filters: string[]
  title: string
  every: number | null
  event: boolean
  finished: boolean
  trouble: string | null
  groups: { agent: string; routines: string[] }[]
  icons: { target: string; when: string; reminder: string }
  next: {
    kind: string
    at?: number
    week?: number
    minutes?: number
    h?: number
    m?: number
  }
  caption: { kind: string; count: number; total: number }
  lanes: string[]
  range: { from: number; to: number }
  future: number[]
  ticks: { at: number; day: boolean; pos: number }[]
  runSlots: number
  back: number
  ahead: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVaultShelf {
  headline: string
  tone: string
  icon: string
  counts: { team: number; personal: number; connections: number }
  tab: string
  line: string
  search: string
  listed: number
  kinds: string[]
  icons: { kind: string; icon: string }[]
  access: { everyone: boolean; agents: string[]; personalEveryone: boolean }
  toggled: string[]
  on: boolean
  same: boolean
  problem: string | null
  keyName: string
  reserved: string | null
  title: string
  website: string | null
  insecure: string | null
  contactTitle: string
  formProblem: string | null
  editProblem: string | null
  code: { length: number | null; complete: boolean; short: boolean }
  caps: { roles: number; people: number; agents: number }
  limits: { title: number; keyName: number }
  lineKey: string
  summary: { key: string; value: string }[]
}

export interface InsightConnectorGallery {
  headline: string
  tone: string
  icon: string
  shelves: { key: string; count: number }[]
  suggestions: string[]
  tiles: { id: string; connected: boolean; opens: boolean; locked: boolean }[]
  found: string | null
  actions: string[]
  how: { slack: string; githubApp: string }
  state: string | null
  answer: { kind: string | null; state?: string; code?: string; installation?: number | null; problem?: string }
  installation: number | null
  marks: { icon: string | null; own: string | null; server: string | null; none: string | null }
  hasMark: boolean
  brand: string
  tones: string[]
  monogram: string
  https: boolean
  facts: { tools: number | null; asks: number; how: string; host: string | null }
  related: number
  category: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCalendarPager {
  headline: string
  tone: string
  icon: string
  today: string
  weekday: number
  weekStart: string
  monthStart: string
  nextMonth: string
  strip: { len: number; first: string; last: string }
  pager: { len: number; now: string }
  week: string[]
  weeks: { cells: (string | null)[] }[]
  range: { from: string; to: string }
  parsed: string | null
  over: boolean
  on: boolean
  allDay: boolean
  series: boolean
  once: boolean
  others: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSlideDeck {
  headline: string
  tone: string
  icon: string
  deck: { w: number; h: number }
  scale: number
  height: number
  fit: { w: number; h: number; left: number; top: number }
  frame: { left: number; top: number; width: number; height: number; rot: number }
  slop: { top: number; bottom: number; left: number; right: number }
  numbers: (number | null)[]
  paragraphs: { marker: string | null; markerAt: number; indent: number; align: string | null }[]
  look: { weight: string | null; style: string | null; decoration: string | null; color: string | null }
  editor: string
  texts: string[]
  key: string
  move: number | null
  start: number
  placeholder: string | null
  part: string
  heldText: boolean
  gap: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFileView {
  headline: string
  tone: string
  icon: string
  document: { name: string; view: string; type: string; ext: string; size: number | null }
  picture: { name: string; view: string; type: string; ext: string; mime: string }
  pdf: { name: string; view: string; type: string; previewable: boolean }
  clock: string
  still: number
  video: { w: number; h: number }
  image: { w: number; h: number }
  maxPicture: number
  tile: { width: number; key: string }
  safe: string
  download: { uri: string; needsSession: boolean }
  outside: { uri: string; needsSession: boolean }
  list: string
  decoded: { id: string; version: number | null; view: string | null }[]
  media: string | null
  chunks: number
  pdfMax: number
  localPdf: boolean
  path: string
  step: number | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveTalk {
  headline: string
  tone: string
  icon: string
  kind: string | null
  sheet: { sheet: string; range: string } | null
  line: { state: string; agent?: string | null; text?: string | null; count: number }
  last: string
  ask: string
  agent: string | null
  canvasPins: number
  pins: number
  open: number
  old: number
  anchor: { x: number; y: number }
  under: number | null
  point: { x: number; y: number }
  draft: { id: string; n: number } | null
  page: number
  sending: number
  quote: {
    label: string
    mark: { x: number; y: number; w: number | null; h: number | null } | null
    time: number | null
    page: number | null
    version: number | null
  }
  key: string
  draftPin: string
  pinSize: { w: number; h: number }
  lineKey: string
  summary: { key: string; value: string }[]
}

export interface InsightCanvasBoard {
  headline: string
  tone: string
  icon: string
  distance: number
  target: number
  frameName: number
  note: { text: number; pad: number; colors: string[] }
  newNote: { w: number; h: number }
  newText: { w: number; h: number }
  picture: { w: number; h: number }
  pen: { color: string; width: number; marker: boolean }
  inks: number
  pending: string
  failure: string
  retryable: boolean
  stretchable: { note: boolean; locked: boolean; arrow: boolean }
  ratio: { image: boolean; note: boolean }
  ink: { black: boolean; white: boolean }
  stroke: { x: number; y: number; w: number; h: number; points: number[] }
  cropped: { crop: { x: number; y: number; w: number; h: number }; x: number; y: number; w: number; h: number }
  head: number[]
  minCrop: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSkyField {
  headline: string
  tone: string
  icon: string
  bayer: number
  sky: number
  fuse: number
  bar: number
  track: number
  sweep: number
  pill: number
  pillWork: number
  horizon: number
  sprite: { x: number; y: number; ghost: boolean }
  blink: boolean
  grid: { w: number; h: number }
  cell: { x: number; y: number; u: number; v: number }
  webTone: number
  shaderTone: number
  rgba: number[]
  palette: { pal: number[]; last: number }
  states: number[]
  maxPlanItems: number
  sprites: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightConversations {
  headline: string
  tone: string
  icon: string
  rows: number
  unread: number
  badge: { count: number; mention: boolean }
  count: number
  recent: number
  threads: number
  favorite: string | null
  favoritesFirst: string | null
  quietGeneral: boolean
  quietRemoved: number
  rightHand: string | null
  rest: number
  collapsed: string[]
  toggled: string[]
  sections: { key: string; rows: number }[]
  mission: string | null
  lines: {
    kind: string
    where: string | null
    state: string | null
    progress: { done: number; total: number } | null
    badge: number
  }
  listed: boolean
  title: string
  latest: number
  questions: number
  waiting: number
  trouble: { kind: string; problem: string | null }
  closed: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSheetCamera {
  headline: string
  tone: string
  icon: string
  x: number
  y: number
  zoom: number
  visible: { r1: number; c1: number; r2: number; c2: number }
  pane: { x: number; y: number }
  rows: number
  cols: number
  minZoom: number
  maxZoom: number
  headerH: number
  rowHeader: number
  frozen: { x: number; y: number }
  drawn: { r1: number; c1: number; r2: number; c2: number }
  cell: { row: number; col: number }
  revealed: { x: number; y: number }
  clamped: { x: number; y: number }
  zoomed: { x: number; y: number; s: number }
  edge: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCanvasCamera {
  headline: string
  tone: string
  icon: string
  x: number
  y: number
  zoom: number
  view: { w: number; h: number }
  center: { x: number; y: number }
  dots: number
  minZoom: number
  maxZoom: number
  fitPad: number
  dotStep: number
  world: { x: number; y: number }
  zoomed: { x: number; y: number; s: number }
  panned: { x: number; y: number }
  fitted: { x: number; y: number; s: number }
  peer: { x: number; y: number; w: number; h: number; zoom: number }
  alpha: number
  same: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWallpaper {
  headline: string
  tone: string
  icon: string
  kind: string
  color: string | null
  label: string
  resolved: string | null
  photo: string | null
  dim: number
  own: boolean
  kinds: string[]
  hues: string[]
  neutrals: string[]
  sky: string[]
  drawings: string[]
  autoSky: string | null
  fallbackAuto: string | null
  photoPath: string
  photoDim: number | null
  badPath: boolean
  same: boolean
  summary: { key: string; value: string }[]
  line: string
}

export interface InsightChatLook {
  headline: string
  tone: string
  icon: string
  style: string
  chatTone: string
  dm: boolean
  right: boolean
  faces: boolean
  text: string
  words: number
  lineHeight: number
  styles: string[]
  tones: string[]
  sizes: string[]
  defaults: { key: string; value: string }[]
  personal: string
  phone: string
  dmDefault: { style: string; faces: boolean }
  chosenLook: [string, string]
  chosenText: [number, number]
  rhythm: [number, number, number, number]
  summary: { key: string; value: string }[]
  line: string
}

export interface InsightMessageReceipts {
  headline: string
  tone: string
  icon: string
  seen: string[]
  status: string | null
  agents: string[]
  done: boolean
  referenced: string[]
  mentionNeeded: boolean
  picking: boolean
  ticks: string
  phases: string[]
  phaseLabels: { phase: string; label: string }[]
  picked: string
  outage: string
  handled: string[]
  lateSeen: string[]
  steer: string
  expected: string[]
  nobody: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightHumanCheck {
  headline: string
  tone: string
  icon: string
  event: string | null
  token: string | null
  code: string | null
  asking: boolean
  broken: boolean
  stays: boolean
  actions: string[]
  themes: string[]
  events: string[]
  origins: string[]
  refusal: boolean
  header: [string, string] | null
  pageUrl: string
  box: { narrow: boolean; width: number; height: number }
  narrowBox: number
  lookalike: boolean
  userPart: boolean
  brokenLine: string
  tokenLine: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPictureZoom {
  headline: string
  tone: string
  icon: string
  scale: number
  doubleTap: number
  max: number
  roomX: number
  roomY: number
  fitted: { width: number; height: number }
  rect: { x: number; y: number; width: number; height: number }
  placed: { x: number; y: number; scale: number }
  zoomAtMiddle: number
  tap: { x: number; y: number }
  rubber: number
  clamped: number
  resisted: number
  closes: boolean
  slowClose: boolean
  direction: number
  progress: number
  pulled: { x: number; y: number; scale: number }
  line: string
}

export interface InsightTypeScale {
  headline: string
  tone: string
  icon: string
  os: string
  style: string
  size: number | null
  lineHeight: number | null
  weight: string | null
  tracking: number | null
  variant: string
  variantSize: number | null
  variantWeight: string | null
  styles: string[]
  variants: string[]
  oses: string[]
  chromeMax: number
  androidWeight: string | null
  androidTracking: number | null
  labelAndroid: { size: number; weight: string } | null
  scaleLarge: number
  scaled: [number, number]
  count: { size: number; line: number; weight: string }
  badge: number
  readingMiddle: number
  capsMiddle: number
  lead: [number, number]
  line: string | null
  summary: { key: string; value: string }[]
}

export interface InsightAppLinks {
  headline: string
  tone: string
  icon: string
  url: string
  href: string | null
  web: string | null
  app: boolean
  sections: number
  webOnly: string[]
  general: string | null
  devices: string | null
  thread: string | null
  drive: string | null
  other: string | null
  own: string | null
  chat: string
  safe: string
  summary: { key: string; value: string }[]
  line: string | null
}

export interface InsightChatPull {
  headline: string
  tone: string
  icon: string
  pull: number
  reveal: number
  reached: boolean
  opacity: number
  shift: number
  settle: string
  ms: number
  revealAt: number
  rubber: number
  finger20: number
  finger100: number
  half: { opacity: number; shift: number }
  giveWay: number
  rowMine: number
  rowOther: number
  pan: boolean
  noPan: boolean
  reducedMs: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPhoneActions {
  headline: string
  tone: string
  icon: string
  kind: string
  fingerprint: string
  pill: string
  approval: boolean
  decision: string
  unlock: boolean
  reply: string | null
  kinds: string[]
  denyDecision: string
  reviewDecision: string
  answered: boolean
  approvalAction: boolean
  pickAction: boolean
  picked: string | null
  typed: string | null
  questionLine: string
  present: boolean
  alreadyShown: boolean
  denial: string
  replyAction: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightHubPages {
  headline: string
  tone: string
  icon: string
  page: string
  title: string
  group: string
  known: boolean
  settings: string
  index: number | null
  next: string
  previous: string
  pages: string[]
  flow: string[]
  notch: string[]
  mail: string[]
  settingsPages: { page: string; key: string }[]
  icons: { page: string; icon: string }[]
  unknownSection: string
  flowLine: string
  dictationNext: string
  mailPrevious: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWhatsappRest {
  headline: string
  tone: string
  icon: string
  device: string | null
  link: string | null
  me: string | null
  chats: number
  version: string | null
  assets: number | null
  links: string[]
  qrPath: { path: string; seconds: number } | null
  launch: string[]
  errorCode: string | null
  zip: string | null
  checksum: string | null
  binary: string
  allowed: boolean
  stored: string[]
  openwa: { link: string }
  line: number
  summary: { key: string; value: string }[]
}

export interface InsightWhatsappGateway {
  headline: string
  tone: string
  icon: string
  kind: string
  name: string
  url: string
  header: string
  received: boolean
  chat: string | null
  sender: string | null
  media: string | null
  fromMe: boolean | null
  mentions: boolean | null
  kinds: string[]
  signature: string
  verified: boolean
  wrongSecret: boolean
  openwaMedia: string | null
  document: string | null
  group: boolean
  same: boolean
  line: string | null
  summary: { key: string; value: string }[]
}

export interface InsightVoiceWeb {
  headline: string
  tone: string
  icon: string
  web: boolean
  query: string | null
  question: boolean
  request: boolean
  app: string | null
  webWords: number
  verbs: number
  questionRaw: boolean
  requestRaw: boolean
  appRaw: string | null
  spoken: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceParse {
  headline: string
  tone: string
  icon: string
  words: number
  cleaned: string[]
  line: string
  volume: number | null
  parts: string[]
  interjections: string[]
  infinitives: { infinitive: string; imperative: string }[]
  imperative: string
  articles: string
  conjunctions: string[]
  volumeOf: number | null
  overVolume: number | null
  split: string[]
  instead: string[]
  cleanedAgain: string[]
  summary: { key: string; value: string }[]
}

export interface InsightTurnSnapshot {
  headline: string
  tone: string
  icon: string
  record: string
  prompt: string
  files: number
  new: number
  added: number
  removed: number
  lines: number
  largest: string | null
  failed: number
  records: string[]
  kinds: string[]
  turnPill: string | null
  servicePill: string | null
  name: string
  share: number
  actionLine: string
  filesLine: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceSettings {
  headline: string
  tone: string
  icon: string
  language: string
  locale: string
  french: boolean
  listen: string
  engine: string
  gender: string
  rate: number
  pitch: number
  mic: string
  speech: string
  allowed: boolean
  keys: { name: string; key: string }[]
  engines: string[]
  answers: string[]
  listens: string[]
  frenchLocale: string
  unknownLanguage: string
  unknownListen: string
  malePitch: number
  clampedRate: number
  speakDefault: boolean
  weatherReady: boolean
  pitchKey: string
  micLabel: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceAnswer {
  headline: string
  tone: string
  icon: string
  topic: string
  service: string
  configured: boolean
  french: boolean
  sessions: number
  services: { topic: string; name: string }[]
  stripe: string
  github: string
  agents: string
  weather: string
  notConnected: string
  stateText: string
  weatherText: string
  plural: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceTopics {
  headline: string
  tone: string
  icon: string
  question: boolean
  action: boolean
  topic: string | null
  label: string
  known: boolean
  weather: boolean
  when: string
  plan: boolean
  planKind: string
  service: boolean
  topics: string[]
  labels: { topic: string; label: string }[]
  weatherTopic: string | null
  weatherWhen: string
  commandTopic: string | null
  commandLine: string
  codexPlan: string | null
  sentMail: string | null
  music: string | null
  pills: string | null
  namedOnly: string | null
  isService: boolean
  planKindOf: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceMail {
  headline: string
  tone: string
  icon: string
  recipient: string
  file: string | null
  folder: string | null
  subject: string | null
  body: string | null
  instruction: string | null
  guided: boolean
  attach: boolean
  addressed: string
  email: string | null
  spelled: boolean
  folderOf: string | null
  subjectAnswer: string
  recipientAnswer: string
  repeated: string
  candidates: string[]
  french: boolean
  simple: string
  attachment: string | null
  summary: { key: string; value: string }[]
}

export interface InsightFlowLanguages {
  headline: string
  tone: string
  icon: string
  chosen: string
  known: boolean
  languages: number
  variants: number
  hints: number
  chosenHint: string | null
  family: string | null
  asSpoken: string
  englishName: string
  base: string
  subtag: string | null
  variant: boolean
  same: boolean
  englishFamily: number
  sortedFirst: string | null
  unknown: string | null
  none: string
  hintTr: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightModelDownload {
  headline: string
  tone: string
  icon: string
  state: string
  known: boolean
  label: string
  action: string
  ready: boolean
  needs: boolean
  percent: string | null
  error: string | null
  languages: number
  model: string
  states: string[]
  labels: { state: string; label: string }[]
  actions: { state: string; action: string }[]
  failedLine: string
  unknownState: string
  readyLabel: string
  fallback: string
  fallbackApple: string
  line: string
  summary: { key: string; value: string }[]
  failedSummary: { key: string; value: string }[]
}

export interface InsightPillFrame {
  headline: string
  tone: string
  icon: string
  phase: string
  active: boolean
  edge: string
  vertical: boolean
  width: number
  height: number
  panelWidth: number
  panelHeight: number
  bars: number
  announcement: string | null
  phases: string[]
  edges: string[]
  resting: number[]
  open: number[]
  barsLength: number
  barTop: number
  messageWidth: number
  quoteWidth: number
  thinking: number
  frame: number[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightMochiTroupe {
  headline: string
  tone: string
  icon: string
  walkers: number
  roaming: number
  line: string
  order: number[]
  smallest: number | null
  largest: number | null
  hello: boolean
  range: number[]
  speed: number[]
  rest: number[]
  stepMax: number
  meet: number
  helloEvery: number
  pokeShare: number
  liftShare: number
  drawX: number
  shadow: number
  moved: number
  poked: boolean
  summary: { key: string; value: string }[]
}

export interface InsightDictionary {
  headline: string
  tone: string
  icon: string
  words: number
  replacements: number
  snippets: number
  useful: boolean
  latestWord: string | null
  lastReplacement: string | null
  lastSnippet: string | null
  files: {
    folder: string
    words: string
    history: string
    stats: string
    snippets: string
    styles: string
  }
  duplicate: string[] | null
  added: string[] | null
  replaced: { from: string; to: string }[] | null
  found: string | null
  preview: string
  snippetLine: string
  usefulAtZero: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFlowSettings {
  headline: string
  tone: string
  icon: string
  engine: string
  known: boolean
  style: string
  days: number
  kept: boolean
  forever: boolean
  history: string
  apps: number
  styles: string
  engines: string[]
  keys: {
    engine: string
    history: string
    cleanup: string
    prompt: string
    translate: string
    style: string
  }
  fallbackEngine: string
  fallbackStyle: string
  mail: string
  unknownApp: string
  mailLine: string
  neverLabel: string
  foreverLabel: string
  cutoff: number | null
  keptToday: boolean
  translate: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightChartBars {
  headline: string
  tone: string
  icon: string
  days: number
  wide: boolean
  spacing: number
  labelEvery: number
  labels: string[]
  heights: number[]
  peak: number | null
  quiet: number
  apps: { name: string; words: number; share: number }[]
  hasApps: boolean
  weekWide: boolean
  weekTone: string
  weekLabel: string
  dayNumber: string
  firstHeight: number
  appsLine: string
  top: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCleanup {
  headline: string
  tone: string
  icon: string
  said: number
  cleaned: number
  growth: number
  believed: boolean
  transform: boolean
  sections: string[]
  model: string
  timeout: number
  toolStart: number
  unwrapped: string
  tagged: string
  tone2: string
  app: string | null
  wordLine: string | null
  fillerOnly: boolean
  cleanSystem: string
  promptSystem: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFlowHistory {
  headline: string
  tone: string
  icon: string
  days: number
  entries: number
  today: number
  titles: string[]
  todayTitle: string
  yesterdayTitle: string
  olderTitle: string
  found: number
  firstLine: string
  words: number
  dayKey: string
  apart: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightNoteCorrect {
  headline: string
  tone: string
  icon: string
  lines: number
  fixed: number
  batches: number
  names: number
  fixable: number
  parsed: { lines: [number, string][]; speakers: [string, string][] } | null
  plausible: boolean
  rewrite: boolean
  distance: number
  terms: string[]
  raw: string | null
  named: boolean
  given: boolean
  batch: number
  tokens: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightNoteSummary {
  headline: string
  tone: string
  icon: string
  engine: string
  label: string
  known: boolean
  writes: boolean
  words: number
  parts: number
  split: boolean
  engines: string[]
  labels: { engine: string; label: string }[]
  fallback: string
  person: string
  limit: number
  tokens: number
  partSize: number
  shape: {
    title: string
    summary: string
    key_points: string[]
    todos: { text: string; owner: string | null; due: string | null }[]
    limits: { titleWords: number; keyPoints: number }
  }
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveActivity {
  headline: string
  tone: string
  icon: string
  toneName: string
  colour: string
  compact: string
  active: boolean
  bar: boolean[]
  approval: boolean
  timer: boolean
  others: number
  waitingCompact: string
  approvalWaiting: boolean
  maxSteps: number
  steps: number
  doneText: string
  questionText: string
  quietText: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPhoneNotify {
  headline: string
  tone: string
  icon: string
  quiet: boolean
  announced: number
  silenced: number
  waiting: number
  notifyDone: boolean
  mochiSounds: boolean
  fresh: number
  quietFrom: number
  quietTo: number
  question: string | null
  answeredInApp: string | null
  pick: string
  picked: number | null
  event: string | null
  repeat: string | null
  kept: string[]
  approval: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightServiceSnapshot {
  headline: string
  tone: string
  icon: string
  connected: number
  services: number
  warnings: number
  rows: { pill: string; connected: boolean; tone: string | null; line: string }[]
  writes: number
  deleted: string[]
  record: string
  pill: string | null
  phone: boolean
  session: boolean
  notConnected: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightServiceDetail {
  headline: string
  tone: string
  icon: string
  toneName: string
  label: string
  colour: string
  face: string
  known: boolean
  sections: number
  confirmFirst: number
  result: boolean | null
  record: string
  pill: string | null
  offered: boolean
  wrongTarget: boolean
  confirm: string | null
  plainRuns: string | null
  resultLine: string
  bannerFor: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentBackdrop {
  headline: string
  tone: string
  icon: string
  glow: string
  dull: boolean
  points: { x: number; y: number }[]
  drifting: number
  frameMs: number
  whiteGlow: string
  redGlow: string
  badGlow: string
  center: [number, number]
  drift: number
  wrapped: number
  alphas: number[]
  grid: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightTurnArchive {
  headline: string
  tone: string
  icon: string
  turns: number
  files: number
  added: number
  removed: number
  sessions: number
  kept: number
  pastFirst: number | null
  lines: string
  todayMidnight: number
  hasContent: boolean
  emptyTurn: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSpotlightIndex {
  headline: string
  tone: string
  icon: string
  records: number
  expired: number
  enabled: boolean
  domain: string
  id: string
  pill: string | null
  title: string
  keywords: string[]
  snippet: string
  short: string
  description: string
  expiryDays: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPortfolio {
  headline: string
  tone: string
  icon: string
  total: string
  holdings: number
  exchanges: number
  allocations: { symbol: string; share: number }[]
  largest: { symbol: string; share: number } | null
  formatBig: string
  formatDust: string
  amountSmall: string
  coinbaseKey: string
  coinbaseSecret: string
  okxPassphrase: boolean
  prefix: string
  ethChains: number
  btcChains: number
  change: string
  exchangesList: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCryptoQuotes {
  headline: string
  tone: string
  icon: string
  coins: number
  up: number
  rows: { symbol: string; price: string; change: string; direction: string; spark: number }[]
  pairUsd: string
  pairEur: string
  ticker: [number, number] | null
  candles: number[]
  parsed: string[]
  alert: number
  big: string
  small: string
  change: string
  exchange: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightInboxSweep {
  headline: string
  tone: string
  icon: string
  entries: number
  kept: number
  removing: number
  hidden: number
  keepDays: number
  keepMs: number
  hiddenSwept: boolean
  staleAfter: boolean
  freshStamp: boolean
  animationMs: number
  progressAt: number
  growAt: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightClipboardPaste {
  headline: string
  tone: string
  icon: string
  files: number
  target: string | null
  outcome: string
  playsSound: boolean
  refusal: string | null
  text: string
  refusedOutcome: string
  refusedWhy: string | null
  noFiles: string | null
  noTarget: string | null
  restores: boolean
  keepsTheirs: boolean
  restoreMs: number
  waitMs: number
  maxFiles: number
  truncated: boolean
  closes: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightNowPlayingBar {
  headline: string
  tone: string
  icon: string
  fraction: number
  elapsed: string
  left: string
  dragging: boolean
  canSeek: boolean
  height: number
  knob: boolean
  volume: number
  glyph: string
  dragFraction: number
  dragElapsed: string
  seekHalf: number
  atHalf: number
  idleHeight: number
  activeHeight: number
  volumeAt: number
  long: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightStripeBalance {
  headline: string
  tone: string
  icon: string
  primary: string | null
  currencies: number
  charges: number
  firstCharge: string | null
  firstStatus: string | null
  secretKey: string
  publishableKey: string
  usable: boolean
  error401: string
  error403: string
  symbol: string
  noSymbol: string
  keep: number
  poll: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightNoteBuilder {
  headline: string
  tone: string
  icon: string
  speakers: number
  lines: number
  mine: number
  others: number
  shares: { speaker: string; share: number }[]
  solid: string[]
  merged: string[]
  echoRemoved: boolean
  pauseSeconds: number
  maxLineSeconds: number
  meId: string
  speakersNamed: string[]
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPhoneInstructions {
  headline: string
  tone: string
  icon: string
  executable: string | null
  expired: boolean
  refusal: string | null
  poll: number
  arguments: string[]
  pushes: boolean
  fastPoll: number
  slowPoll: number
  maxAge: number
  canRun: boolean
  noClaude: string | null
  tooOld: string | null
  popped: string | null
  plain: string | null
  folder: string | null
  resume: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPulseEvents {
  headline: string
  tone: string
  icon: string
  mine: number
  review: number
  branches: number
  pending: boolean
  stale: boolean
  events: { kind: string; subject: string }[]
  alert: { kind: string; text: string; id: string } | null
  kinds: string[]
  ciFailure: string
  ciPending: string
  reviewApproved: string
  failureWord: string
  pendingWord: string
  pollSeconds: number
  firstPoll: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightContributions {
  headline: string
  tone: string
  icon: string
  total: number
  weeks: number
  days: number
  active: number
  quiet: number
  longestRun: number
  counted: number
  busiest: { date: string; count: number } | null
  levels: number[]
  monthDays: number
  yearWeeks: number
  firstLevel: string
  topLevel: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSettingsFile {
  headline: string
  tone: string
  icon: string
  file: string
  safe: boolean
  hooks: number
  event: string
  backup: string
  temp: string
  mode: number
  absent: boolean
  blank: boolean
  badHooks: boolean
  shownWins: boolean
  staleWins: boolean
  backupTaken: string
  keptMode: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLaunchScript {
  headline: string
  tone: string
  icon: string
  terminal: string
  canLaunch: boolean
  way: string
  opensFile: boolean
  warpOpens: boolean
  kittyArgv: string[] | null
  ghosttyArgv: string[] | null
  prompt: string
  hasPrompt: boolean
  dropped: number
  drop: string
  script: string
  quoted: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightClaudeHost {
  headline: string
  tone: string
  icon: string
  host: string | null
  name: string
  pill: string
  terminal: boolean
  cards: boolean
  hooks: number
  hooksPresent: boolean
  fromProgram: string | null
  programBundle: string | null
  editorName: string
  editorPill: string
  terminalNames: number
  warpId: string | null
  hookLine: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWorkStreak {
  headline: string
  tone: string
  icon: string
  going: boolean
  worked: number | null
  tiredness: number
  mood: string
  untilSleepy: number | null
  breakGap: number
  sleepyAfter: number
  verySleepyAfter: number
  moments: number
  needed: number
  phoneNeeded: number
  shouldAsk: boolean
  asked: string | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightShortcutSpecs {
  headline: string
  tone: string
  icon: string
  actionCount: number
  display: string | null
  carbon: number | null
  keyCode: number | null
  flags: number | null
  island: string | null
  islandEnabled: boolean
  clashes: string[]
  nonAppStore: string[]
  enabled: number
  islandKey: string
  chatKey: string
  keyName: string
  hasModifier: boolean | null
  line: string
  summary: { key: string; value: string }[] | null
}

export interface InsightApprovalQueue {
  headline: string
  tone: string
  icon: string
  count: number
  head: string | null
  pill: string | null
  tool: string | null
  position: number | null
  mixed: boolean
  full: boolean
  free: number
  max: number
  timeout: number
  left: number | null
  expired: number
  toolResolved: number
  sessionResolved: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightQuestionQueue {
  headline: string
  tone: string
  icon: string
  count: number
  head: string | null
  pill: string | null
  record: string | null
  slot: number | null
  full: boolean
  free: number
  max: number
  claudeCount: number
  secondSlot: number | null
  secondRecord: string | null
  cursorRecord: string | null
  timeout: number
  left: number | null
  timedOut: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCaptionBox {
  headline: string
  tone: string
  icon: string
  width: number
  height: number
  textWidth: number
  full: number
  twoLine: number
  body: number
  more: boolean
  expanded: boolean
  scrolls: boolean
  chevron: number
  heard: string
  listening: string
  hidesIn: number
  hangsAt: number
  maxBody: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceIntents {
  headline: string
  tone: string
  icon: string
  kind: string
  label: string
  intentCount: number
  complete: boolean
  reversible: boolean
  inverse: string | null
  missing: string | null
  musicTargets: string[]
  replace: string
  replaceComplete: boolean
  list: string
  listCount: number
  pauseComplete: boolean
  playBare: boolean
  question: string | null
  result: string
  mail: string
  nextMail: string | null
  askAgain: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightEntityResolve {
  headline: string
  tone: string
  icon: string
  query: string
  normalised: string
  id: string | null
  by: string
  aliasWord: string
  fuzzy: string | null
  fuzzyDistance: number | null
  ambiguous: string
  aliasCount: number
  isAlias: boolean
  near: boolean
  exact: string | null
  nearMatches: { id: string; distance: number }[]
  distance: number
  tolerance: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightTranscriptLog {
  headline: string
  tone: string
  icon: string
  count: number
  kept: number
  newest: string | null
  origin: string | null
  label: string | null
  common: string | null
  origins: string[]
  labels: { origin: string; label: string }[]
  parserCount: number | null
  lastParser: string | null
  age: string
  short: string
  worth: boolean
  text: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightEnergyVad {
  headline: string
  tone: string
  icon: string
  rate: number
  active: boolean
  calibrating: boolean
  noise: number
  power: string
  ratio: number
  calibLimit: number
  silenceLimit: number
  activeLimit: number
  silenceMs: number
  calibMs: number
  slowerCalib: number
  rise: number
  fall: number
  quietLine: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWakePhrase {
  headline: string
  tone: string
  icon: string
  matched: boolean
  command: string
  end: number
  normalised: string
  aliases: number
  patterns: number
  heads: string[]
  wakeWord: boolean
  head: boolean
  repeats: number
  start: number | null
  bare: string
  missing: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightTurnEnd {
  headline: string
  tone: string
  icon: string
  silence: number
  label: string
  extending: boolean
  words: number
  needsRoom: boolean
  answer: number
  ceiling: number
  left: number
  over: boolean
  ends: boolean
  closer: string | null
  endLine: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSessionBoard {
  headline: string
  tone: string
  icon: string
  sessions: number
  waiting: number
  shown: string | null
  rank: string | null
  lists: boolean
  best: string | null
  hold: boolean
  popOut: boolean
  foldsAt: number | null
  places: string[]
  steps: number
  maxSteps: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLinkProtocol {
  headline: string
  tone: string
  icon: string
  version: number
  port: number
  service: string
  fingerprint: string | null
  txt: { v: string; fp: string } | null
  instance: string
  tokenOk: boolean
  tokenLength: number
  link: string
  local: boolean
  localV6: boolean
  color: boolean
  project: string | null
  steps: string[]
  maxLine: number
  sessionsMax: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPowerLid {
  headline: string
  tone: string
  icon: string
  state: string
  battery: number | null
  rule: boolean
  summary: { key: string; value: string }[]
}

export interface InsightTailnet {
  headline: string
  tone: string
  icon: string
  hosts: number
  tailnet: number
  lan: number
  dns: string
  summary: { key: string; value: string }[]
}

export interface InsightFreeDay {
  headline: string
  tone: string
  icon: string
  state: string
  bots: number
  left: number
  summary: { key: string; value: string }[]
}

export interface InsightTeach {
  headline: string
  tone: string
  icon: string
  steps: number
  shots: number
  place: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentProfiles {
  headline: string
  tone: string
  icon: string
  profiles: number
  claude: number
  codex: number
  slug: string
  summary: { key: string; value: string }[]
}

export interface InsightMessageSearch {
  headline: string
  tone: string
  icon: string
  hits: number
  words: number
  snippet: string
  summary: { key: string; value: string }[]
}

export interface InsightVoiceText {
  headline: string
  tone: string
  icon: string
  words: number
  seconds: number
  spoken: string
  summary: { key: string; value: string }[]
}

export interface InsightDocBlocks {
  headline: string
  tone: string
  icon: string
  blocks: number
  charts: number
  images: number
  fixed: string
  summary: { key: string; value: string }[]
}

export interface InsightSlideLayout {
  headline: string
  tone: string
  icon: string
  slides: number
  visuals: number
  kind: string
  summary: { key: string; value: string }[]
}

export interface InsightSideThreads {
  headline: string
  tone: string
  icon: string
  threads: number
  live: number
  rollUp: string
  summary: { key: string; value: string }[]
}

export interface InsightDocSheets {
  headline: string
  tone: string
  icon: string
  sheets: number
  rows: number
  name: string
  summary: { key: string; value: string }[]
}

export interface InsightWorkNotes {
  headline: string
  tone: string
  icon: string
  sent: number
  left: number
  note: string
  summary: { key: string; value: string }[]
}

export interface InsightDocMake {
  headline: string
  tone: string
  icon: string
  made: number
  images: number
  name: string
  summary: { key: string; value: string }[]
}

export interface InsightTodayDigest {
  headline: string
  tone: string
  icon: string
  needs: number
  done: number
  day: string
  summary: { key: string; value: string }[]
}

export interface InsightHandoffs {
  headline: string
  tone: string
  icon: string
  hops: number
  bots: number
  paused: boolean
  summary: { key: string; value: string }[]
}

export interface InsightChatGoals {
  headline: string
  tone: string
  icon: string
  goals: number
  active: number
  percent: number
  status: string
  summary: { key: string; value: string }[]
}

export interface InsightUsageSources {
  headline: string
  tone: string
  icon: string
  sources: number
  logs: number
  databases: number
  dir: string
  summary: { key: string; value: string }[]
}

export interface InsightUsageDb {
  headline: string
  tone: string
  icon: string
  rows: number
  databases: number
  skipped: number
  database: string
  summary: { key: string; value: string }[]
}

export interface InsightUsageLogs {
  headline: string
  tone: string
  icon: string
  models: number
  tokens: number
  cost: number
  summary: { key: string; value: string }[]
}

export interface InsightPhonePush {
  headline: string
  tone: string
  icon: string
  devices: number
  queue: number
  collapse: string
  summary: { key: string; value: string }[]
}

export interface InsightOsNotices {
  headline: string
  tone: string
  icon: string
  access: string
  channel: string
  seq: number
  summary: { key: string; value: string }[]
}

export interface InsightLoginScopes {
  headline: string
  tone: string
  icon: string
  members: number
  mode: string
  line: string
  scope: string
  summary: { key: string; value: string }[]
}

export interface InsightPlanLimits {
  headline: string
  tone: string
  icon: string
  windows: number
  agents: number
  state: string
  summary: { key: string; value: string }[]
}

export interface InsightSkillLibrary {
  headline: string
  tone: string
  icon: string
  skills: number
  taught: number
  slug: string
  summary: { key: string; value: string }[]
}

export interface InsightFileStore {
  headline: string
  tone: string
  icon: string
  files: number
  pages: number
  name: string
  summary: { key: string; value: string }[]
}

export interface InsightAcpRegistry {
  headline: string
  tone: string
  icon: string
  kind: string
  agents: number
  builtins: number
  packagename: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentCursor {
  headline: string
  tone: string
  icon: string
  support: string
  glide: number
  reaction: string
  summary: { key: string; value: string }[]
}

export interface InsightTelegram {
  headline: string
  tone: string
  icon: string
  channels: number
  allowed: number
  updates: number
  summary: { key: string; value: string }[]
}

export interface InsightBotBundle {
  headline: string
  tone: string
  icon: string
  threads: number
  files: number
  words: string
  summary: { key: string; value: string }[]
}

export interface InsightBackupFile {
  headline: string
  tone: string
  icon: string
  frames: number
  paths: number
  safe: string
  summary: { key: string; value: string }[]
}

export interface InsightBackups {
  headline: string
  tone: string
  icon: string
  candidates: number
  picked: string
  blocked: boolean
  summary: { key: string; value: string }[]
}

export interface InsightBotScreens {
  headline: string
  tone: string
  icon: string
  screens: number
  awake: number
  watchers: number
  summary: { key: string; value: string }[]
}

export interface InsightAgentSetup {
  headline: string
  tone: string
  icon: string
  state: string
  attempt: number
  progress: number
  summary: { key: string; value: string }[]
}

export interface InsightAgentInput {
  headline: string
  tone: string
  icon: string
  kind: string
  fields: number
  options: number
  summary: { key: string; value: string }[]
}

export interface InsightCharacters {
  headline: string
  tone: string
  icon: string
  count: number
  room: number
  agent: string
  file: string
  summary: { key: string; value: string }[]
}

export interface InsightUpdateResume {
  headline: string
  tone: string
  icon: string
  verdict: string
  queued: number
  threads: number
  summary: { key: string; value: string }[]
}

export interface InsightAppUpdate {
  headline: string
  tone: string
  icon: string
  state: string
  percent: number
  version: string
  summary: { key: string; value: string }[]
}

export interface InsightCloudExport {
  headline: string
  tone: string
  icon: string
  entries: number
  method: number
  crc: number
  summary: { key: string; value: string }[]
}

export interface InsightMochiGeometry {
  headline: string
  tone: string
  icon: string
  eyes: number
  radius: number
  points: number
  summary: { key: string; value: string }[]
}

export interface InsightDeviceLogin {
  headline: string
  tone: string
  icon: string
  state: string
  url: string
  code: string
  expires: number
  summary: { key: string; value: string }[]
}

export interface InsightAppsDir {
  headline: string
  tone: string
  icon: string
  listed: number
  unlisted: number
  reason: string
  summary: { key: string; value: string }[]
}

export interface InsightCloudPages {
  headline: string
  tone: string
  icon: string
  pages: number
  hash: string
  sealed: boolean
  summary: { key: string; value: string }[]
}

export interface InsightCloudFiles {
  headline: string
  tone: string
  icon: string
  copies: number
  size: string
  budget: string
  summary: { key: string; value: string }[]
}

export interface InsightAnalytics {
  headline: string
  tone: string
  icon: string
  queued: number
  flush: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCredit {
  headline: string
  tone: string
  icon: string
  state: string
  line: string
  models: number
  summary: { key: string; value: string }[]
}

export interface InsightMailPlan {
  headline: string
  tone: string
  icon: string
  phase: string
  status: string
  run: string
  file: string
  summary: { key: string; value: string }[]
}

export interface InsightOgg {
  headline: string
  tone: string
  icon: string
  packets: number
  pages: number
  samples: number
  ms: number
  summary: { key: string; value: string }[]
}

export interface InsightCloudCache {
  headline: string
  tone: string
  icon: string
  keys: number
  pruned: number
  file: string
  summary: { key: string; value: string }[]
}

export interface InsightDiffCard {
  headline: string
  tone: string
  icon: string
  file: string
  added: number
  removed: number
  lines: number
  note: string
  summary: { key: string; value: string }[]
}

export interface InsightAuthReturn {
  headline: string
  tone: string
  icon: string
  port: number
  path: string
  hosts: number
  state: string
  summary: { key: string; value: string }[]
}

export interface InsightPcmAudio {
  headline: string
  tone: string
  icon: string
  header: number
  rate: number
  duration: number
  downmix: number
  summary: { key: string; value: string }[]
}

export interface InsightMcpBridge {
  headline: string
  tone: string
  icon: string
  keys: number
  port: number
  apps: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAppAccounts {
  headline: string
  tone: string
  icon: string
  accounts: number
  default: string
  text: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveFrames {
  headline: string
  tone: string
  icon: string
  tiers: number
  start: number
  skip: number
  slow: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCalendarDetail {
  headline: string
  tone: string
  icon: string
  levels: number
  bookings: number
  day: string
  range: string
  summary: { key: string; value: string }[]
}

export interface InsightWhatsNewView {
  headline: string
  tone: string
  icon: string
  items: number
  stat: string
  button: string
  summary: { key: string; value: string }[]
}

export interface InsightForgeCard {
  headline: string
  tone: string
  icon: string
  providers: number
  section: string
  refresh: string
  title: string
  summary: { key: string; value: string }[]
}

export interface InsightIntegrationCards {
  headline: string
  tone: string
  icon: string
  integrations: number
  label: string
  color: string
  key: string
  summary: { key: string; value: string }[]
}

export interface InsightFlow {
  headline: string
  tone: string
  icon: string
  keys: number
  id: string
  clock: string
  speaker: string
  summary: { key: string; value: string }[]
}

export interface InsightViewRules {
  headline: string
  tone: string
  icon: string
  views: number
  ticker: boolean
  tone_color: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDesktopFrames {
  headline: string
  tone: string
  icon: string
  draw: number
  margin: number
  awake: number
  asleep: number
  summary: { key: string; value: string }[]
}

export interface InsightHubThemes {
  headline: string
  tone: string
  icon: string
  themes: number
  cast: number
  color: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFonts {
  headline: string
  tone: string
  icon: string
  families: number
  windows: number
  linux: number
  script: string
  font: string
  summary: { key: string; value: string }[]
}

export interface InsightUploadCanvas {
  headline: string
  tone: string
  icon: string
  chips: number
  button: string
  font: string
  right: number
  summary: { key: string; value: string }[]
}

export interface InsightPlanPills {
  headline: string
  tone: string
  icon: string
  pills: number
  view: string
  mode: string
  color: string
  summary: { key: string; value: string }[]
}

export interface InsightMiniBots {
  headline: string
  tone: string
  icon: string
  minis: number
  body: number
  canvas: number
  state: string
  summary: { key: string; value: string }[]
}

export interface InsightTicker {
  headline: string
  tone: string
  icon: string
  rows: number
  queue: number
  height: number
  progress: number
  summary: { key: string; value: string }[]
}

export interface InsightRecapPhone {
  headline: string
  tone: string
  icon: string
  week: string
  sessions: string
  agent: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightShareCard {
  headline: string
  tone: string
  icon: string
  width: number
  height: number
  badges: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFrames {
  headline: string
  tone: string
  icon: string
  viewport: string
  onscreen: boolean
  pixels: number
  gate: string
  summary: { key: string; value: string }[]
}

export interface InsightSounds {
  headline: string
  tone: string
  icon: string
  sounds: number
  mochi: number
  volume: number
  file: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSubscriptions {
  headline: string
  tone: string
  icon: string
  providers: number
  on: number
  ready: number
  chip: string
  first: string
  summary: { key: string; value: string }[]
}

export interface InsightUploadSeq {
  headline: string
  tone: string
  icon: string
  markers: number
  drop: number
  progress: number
  phase: string
  follow: number
  summary: { key: string; value: string }[]
}

export interface InsightKeyCombos {
  headline: string
  tone: string
  icon: string
  max: number
  codes: number
  combo: string
  mask: number
  summary: { key: string; value: string }[]
}

export interface InsightCalendar {
  headline: string
  tone: string
  icon: string
  bookings: number
  grid: number
  day: string
  next: string
  summary: { key: string; value: string }[]
}

export interface InsightPillColors {
  headline: string
  tone: string
  icon: string
  palette: number
  colored: number
  color: string
  nearest: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightGreeting {
  headline: string
  tone: string
  icon: string
  markers: number
  end: number
  leave: number
  diameter: number
  bounds: number
  collapse: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWardrobe {
  headline: string
  tone: string
  icon: string
  selections: number
  outfits: number
  selection: string
  season: string
  resolved: string
  label: string
  header: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightIslandAgents {
  headline: string
  tone: string
  icon: string
  known: number
  approvals: number
  fallbacks: number
  name: string
  color: string
  pill: string
  valid: string | null
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightHooks {
  headline: string
  tone: string
  icon: string
  hooks: number
  tools: number
  views: number
  settled: boolean
  view: string
  step: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightFsm {
  headline: string
  tone: string
  icon: string
  states: number
  homeDelay: number
  petitDelay: number
  state: string
  entered: string
  left: string
  due: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSettingsSearch {
  headline: string
  tone: string
  icon: string
  pages: number
  kinds: number
  hits: number
  words: number
  first: string
  hit: string
  label: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightUpdateState {
  headline: string
  tone: string
  icon: string
  phases: number
  checks: number
  offers: number
  phase: string
  version: string
  progress: string
  header: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPhoneChat {
  headline: string
  tone: string
  icon: string
  allowed: number
  providers: number
  max: number
  id: string
  provider: string | null
  model: string | null
  usable: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightState {
  headline: string
  tone: string
  icon: string
  badges: number
  sources: number
  roles: number
  maxDiffs: number
  ttl: number
  task: string
  kept: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightLaunch {
  headline: string
  tone: string
  icon: string
  projects: number
  targets: number
  name: string
  path: string
  absolute: boolean
  rows: number
  height: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightDiff {
  headline: string
  tone: string
  icon: string
  kinds: number
  tools: number
  path: string
  added: number
  removed: number
  step: string
  parsed: number
  preview: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightPlan {
  headline: string
  tone: string
  icon: string
  titles: number
  windows: number
  claude: string
  codex: string
  color: string
  age: string
  reset: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightClosed {
  headline: string
  tone: string
  icon: string
  styles: number
  height: number
  minWidth: number
  maxWidth: number
  dot: string | null
  claude: string
  music: string
  note: boolean
  width: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAnim {
  headline: string
  tone: string
  icon: string
  eases: number
  modes: number
  closeMs: number
  curve: string
  spring: string
  response: number
  damping: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightSpotify {
  headline: string
  tone: string
  icon: string
  playing: boolean
  position: string
  remaining: string
  progress: string
  volume: string
  track: string
  dance: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightMochiDesktop {
  headline: string
  tone: string
  icon: string
  phases: number
  panel: number
  sleep: number
  distance: number
  gaze: string
  alert: boolean
  pointerMs: number
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightWhatsNew {
  headline: string
  tone: string
  icon: string
  icons: number
  stats: number
  version: string
  title: string
  items: number
  iconName: string
  laterMs: number
  page: string
  hint: boolean
  summary: { key: string; value: string }[]
}

export interface InsightRecap {
  headline: string
  tone: string
  icon: string
  hour: number
  monday: string
  previous: string
  name: string
  seconds: number
  duration: string
  range: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightIslandLayout {
  headline: string
  tone: string
  icon: string
  modes: number
  states: number
  emotes: number
  panel: string
  notch: string
  corner: number
  glow: string
  opacity: number
  project: string
  wash: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCoucouShortcuts {
  headline: string
  tone: string
  icon: string
  modifiers: number
  keys: string
  normalized: string | null
  recorded: string
  clashes: number
  next: number | null
  pill: string | null
  action: string
  summary: { key: string; value: string }[]
}

export interface InsightPills {
  headline: string
  tone: string
  icon: string
  catalog: number
  available: number
  main: string
  declared: number
  subtitle: string
  soon: boolean
  first: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightCoucouMail {
  headline: string
  tone: string
  icon: string
  id: string
  filters: number
  fields: number
  name: string
  messageId: string
  rule: string
  reason: string
  line: string
  plans: boolean
  summary: { key: string; value: string }[]
}

export interface InsightWhatsapp {
  headline: string
  tone: string
  icon: string
  green: string
  states: number
  errors: number
  steps: number
  initials: string
  duration: string
  preview: string
  ago: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightAurora {
  headline: string
  tone: string
  icon: string
  ground: string
  palette: number
  pitch: number
  rows: number
  brightness: string
  fallsRight: boolean
  bayer: number
  sample: string
  var: string
  summary: { key: string; value: string }[]
}

export interface InsightGithub {
  headline: string
  tone: string
  icon: string
  sections: number
  prs: string
  ci: { failing: boolean; color: string; value: string }
  label: string
  repo: string
  url: string | null
  day: string
  alert: { kind: string; text: string; id: string } | null
  summary: { key: string; value: string }[]
}

export interface InsightMail {
  headline: string
  tone: string
  icon: string
  choice: string
  addresses: string[]
  valid: string[]
  level: string
  cap: number
  auto: boolean
  errors: number
  summary: { key: string; value: string }[]
}

export interface InsightMedia {
  headline: string
  tone: string
  icon: string
  moods: number
  agentMoods: number
  categories: string[]
  tool: boolean
  rating: string
  stickers: string
  after: boolean
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightReplyPolicy {
  headline: string
  tone: string
  icon: string
  verdict: string
  silent: boolean
  mustAnswer: boolean
  sentinel: boolean
  visible: string
  reason: string
  lead: number
  summary: { key: string; value: string }[]
}

export interface InsightNotices {
  headline: string
  tone: string
  icon: string
  kinds: number
  quiet: number
  agentOnly: number
  text: string
  publish: boolean
  priority: number
  handoff: string
  summary: { key: string; value: string }[]
}

export interface InsightToolLabels {
  headline: string
  tone: string
  icon: string
  key: string
  app: string | null
  label: string | null
  labelPt: string | null
  humanized: string
  matched: boolean
  technical: boolean
  subject: string
  phrases: string
  line: string
  summary: { key: string; value: string }[]
}

export interface InsightContextBlocks {
  headline: string
  tone: string
  icon: string
  blocks: number
  turns: number
  found: number
  noReply: boolean
  reaction: boolean
  folded: string[]
  conversation: string
  stable: boolean
  summary: { key: string; value: string }[]
}

export interface InsightWork {
  headline: string
  tone: string
  icon: string
  steps: number
  calls: number
  folded: number
  duration: string
  state: string
  apps: number
  quiet: boolean
  header: { steps: string; connectors: string | null; duration: string | null }
  summary: { key: string; value: string }[]
}

export interface InsightChannelAccess {
  headline: string
  tone: string
  icon: string
  channels: number
  summaryLine: string
  hasAdmins: boolean
  pairing: boolean
  approved: number
  provider: string
  creator: string
  api: string
  complete: boolean
  summary: { key: string; value: string }[]
}

export interface InsightLayout {
  headline: string
  tone: string
  icon: string
  panes: number
  groups: number
  depth: number
  orientation: string
  drop: string
  normalized: boolean
  active: string
  ids: string[]
  weights: number[]
  summary: { key: string; value: string }[]
}

export interface InsightDraftStash {
  headline: string
  tone: string
  icon: string
  key: string
  newKey: string
  stamp: number
  entries: number
  drafts: number
  cleared: string
  merged: boolean
  title: string
  compacted: number
  legacy: boolean
  summary: { key: string; value: string }[]
}

export interface InsightService {
  headline: string
  tone: string
  icon: string
  taskName: string
  runKey: string
  unit: string
  modes: number
  platforms: string
  parsed: string[]
  pathMac: string
  pathLinux: string
  drift: boolean
  quote: string
  running: string
  summary: { key: string; value: string }[]
}

export interface InsightPlugins {
  headline: string
  tone: string
  icon: string
  root: string
  staging: string
  settings: string
  validId: boolean
  reserved: boolean
  toolName: boolean
  relativePath: boolean
  manifestVersion: number
  apiVersion: string
  compatible: boolean
  problem: string | null
  staleLock: boolean
  summary: { key: string; value: string }[]
}

export interface InsightCsiTerm {
  headline: string
  tone: string
  icon: string
  prefix: string
  cursorHome: string
  eraseLine: string
  eraseScreen: string
  cursorStyle: string
  paramByte: boolean
  intermediateByte: boolean
  finalByte: boolean
  move: string
  eraseLines: string
  scroll: string
  summary: { key: string; value: string }[]
}

export interface InsightPromptActions {
  headline: string
  tone: string
  icon: string
  idCandidate: boolean
  busyRetryMs: number
  retryIntervalMs: number
  ttlMs: number
  timeout: boolean
  notOwned: boolean
  surface: string | null
  forwarded: boolean
  inFlight: boolean
  summary: { key: string; value: string }[]
}

export interface InsightBotStore {
  headline: string
  tone: string
  icon: string
  id: string
  name: string
  folder: string
  deliverable: string
  valid: boolean
  errors: string[]
  schedules: number
  fleet: boolean
  dangerous: boolean
  dangerousTools: number
  summary: { key: string; value: string }[]
}

export interface InsightModelPrefs {
  headline: string
  tone: string
  icon: string
  levels: string[]
  openaiLevels: string[]
  anthropicLevels: string[]
  modelDefault: string
  chat: string | null
  adaptive: boolean
  label: string
  humanized: string
  openrouter: boolean
  prefs: number
  summary: { key: string; value: string }[]
}

export interface InsightRouter {
  headline: string
  tone: string
  icon: string
  thresholds: { name: string; value: number }[]
  quietMs: number
  addressee: boolean
  selected: string[]
  everyone: boolean
  answered: boolean
  scores: string[]
  social: string | null
  strategy: string
  summary: { key: string; value: string }[]
}

export interface InsightCmdPolicy {
  headline: string
  tone: string
  icon: string
  words: number
  commands: number
  verdict: string
  denied: boolean
  secretPath: boolean
  readOnly: boolean
  repo: string | null
  pushes: number
  inline: boolean
  denyKinds: number
  summary: { key: string; value: string }[]
}

export interface InsightMissions {
  headline: string
  tone: string
  icon: string
  cells: string[]
  counts: { total: number; done: number; doing: number; waiting: number }
  open: boolean
  waiting: { key: string; count: number }[]
  tick: number
  command: { command: string; arg: string } | null
  pr: { number: string; url: string | null } | null
  span: string
  commands: number
  summary: { key: string; value: string }[]
}

export interface InsightNoAi {
  headline: string
  tone: string
  icon: string
  card: {
    agentId: string
    forUserId: string | null
    intent: string
    provider?: string
    autoOpen?: boolean
    own?: string
    signedOut?: boolean
    planLine?: string
    model?: string
    why?: string
    missing?: string
    held?: boolean
  }
  line: string
  state: string
  passes: boolean
  opens: boolean
  brain: string
  kind: string
  choices: number
  firstChoice: string
  autoOpen: boolean | undefined
  summary: { key: string; value: string }[]
}

export interface InsightDevices {
  headline: string
  tone: string
  icon: string
  devices: number
  phones: number
  all: number
  look: string
  portrait: { kind: string; state: string }
  line: string
  rows: number
  link: string
  stage: { kind: string; phone: unknown }
  steps: { states: { key: string; value: string }[]; now: string; open: string; byHand: string[] }
  summary: { key: string; value: string }[]
}

export interface InsightVault {
  headline: string
  tone: string
  icon: string
  authTypes: number
  siteless: boolean
  variable: string
  problem: string | null
  code: string | null
  identifier: boolean
  otp: boolean
  card: { brand: string; last4: string; expMonth: number; expYear: number; name?: string }
  title: string
  expiry: { expMonth: number; expYear: number } | null
  policy: string
  summary: { key: string; value: string }[]
}

export interface InsightToolReplay {
  headline: string
  tone: string
  icon: string
  calls: number
  kept: number
  budget: number
  left: number
  replay: boolean
  followUp: boolean
  credentialField: boolean
  secretTool: boolean
  outcome: string
  sample: string
  summary: { key: string; value: string }[]
}

export interface InsightSecretCleanup {
  headline: string
  tone: string
  icon: string
  reference: string
  kind: string
  prefix: string | null
  known: boolean
  attemptMs: number
  backupMs: number
  storeMs: number
  providerMs: number
  retryDue: number
  backupDue: number
  expired: boolean
  summary: { key: string; value: string }[]
}

export interface InsightAvatar {
  headline: string
  tone: string
  color: string
  hex: string
  rgb: string
  eye: string
  ink: string
  bucket: string
  contrast: string
  invites: number
  initials: string
  background: string
  summary: { key: string; value: string }[]
}

export interface InsightProviders {
  headline: string
  tone: string
  icon: string
  providers: number
  keys: number
  models: number
  usable: number
  guess: string
  label: string
  site: string
  hasPlans: boolean
  billing: boolean
  privacy: boolean
  summary: { key: string; value: string }[]
}

export interface InsightPlans {
  headline: string
  tone: string
  icon: string
  plan: string
  providerPlan: string | null
  models: number
  choice: string
  freeHint: boolean
  keyPlan: boolean
  placeholder: string
  geminiPersonal: boolean
  summary: { key: string; value: string }[]
}

export interface InsightAccounts {
  headline: string
  tone: string
  icon: string
  accounts: number
  plans: number
  state: string
  offersAgain: boolean
  title: string
  action: string
  actionIcon: string
  lendable: boolean
  summary: { key: string; value: string }[]
}

export interface InsightEngine {
  headline: string
  tone: string
  icon: string
  engine: string
  state: string
  off: boolean
  executor: string
  line: string
  modelBrain: boolean
  auto: boolean
  computers: string[]
  summary: { key: string; value: string }[]
}

export interface InsightBrainPicker {
  headline: string
  tone: string
  description: string
  groups: string[]
  free: number
  keywords: string
  auto: boolean
  connect: boolean
  label: string
  summary: { key: string; value: string }[]
}

export interface InsightApprovalRules {
  headline: string
  tone: string
  icon: string
  tool: string
  sqlRead: boolean
  target: string
  command: boolean
  maxActions: number
  actions: number
  rules: number
  summary: { key: string; value: string }[]
}

export interface InsightIteration {
  headline: string
  tone: string
  used: number
  max: number
  warning: boolean
  warningText: string
  ghosts: number
  tools: number
  toolTail: boolean
  steerAfter: number | null
  restartLabel: string
  restartIcon: string
  refunded: number
  summary: { key: string; value: string }[]
}

export interface InsightRrule {
  headline: string
  tone: string
  freq: string
  interval: number
  times: string[]
  weekdays: string[]
  cron: string | null
  cronCompatible: boolean
  workdays: boolean
  error: string
  timezone: string
  summary: { key: string; value: string }[]
}

export interface InsightAutofill {
  headline: string
  tone: string
  icon: string
  controls: number
  otp: number
  checkout: number
  best: string
  tokens: number
  paymentTokens: number
  addressTokens: number
  password: boolean
  summary: { key: string; value: string }[]
}

export interface InsightVerify {
  headline: string
  tone: string
  icon: string
  paths: number
  dirs: number
  proseOnly: boolean
  enabled: boolean
  evidence: string
  nudge: boolean
  nudgeLabel: string
  maxPaths: number
  summary: { key: string; value: string }[]
}

export interface InsightContextPin {
  headline: string
  tone: string
  icon: string
  window: number
  marker: string
  suffix: string
  pinned: boolean
  fallback: boolean
  pinnedSuffix: string
  advertised: number | null
  disagrees: boolean
  known: boolean
  ratio: number
  summary: { key: string; value: string }[]
}

export interface InsightMdTables {
  headline: string
  tone: string
  rows: number
  cols: number
  wide: number
  narrow: boolean
  layout: string
  divider: string
  aligned: number
  summary: { key: string; value: string }[]
}

export interface InsightContextSelect {
  headline: string
  tone: string
  estimate: number
  available: number
  fixed: number
  window: number
  output: number
  fits: boolean
  tooSmall: boolean
  strategy: string
  cache: string
  cacheIcon: string
  kept: number
  omitted: string
  summary: { key: string; value: string }[]
}

export interface InsightPicker {
  headline: string
  tone: string
  bar: string
  used: string
  left: string
  style: string
  resets: string
  featured: string[]
  gauges: number
  levels: number
  width: number
  summary: { key: string; value: string }[]
}

export interface InsightPalette {
  headline: string
  tone: string
  icon: string
  command: string
  needle: string
  results: number
  recentPages: number
  commands: number
  bots: number
  summary: { key: string; value: string }[]
}

export interface InsightShortcuts {
  headline: string
  tone: string
  modifier: string
  quote: string
  commandMenu: string | null
  primary: boolean
  browserShift: boolean
  resolved: { command: string; label: string; icon: string; tone: string }[]
  summary: { key: string; value: string }[]
}

export interface InsightEvalExtra {
  headline: string
  tone: string
  lines: number
  code: number
  median: number
  p90: number
  over1k: number
  over2k: number
  skip: boolean
  module: string
  verdicts: number
  summary: { key: string; value: string }[]
}

export interface InsightConnExtra {
  headline: string
  tone: string
  channels: string[]
  providers: string[]
  selected: number
  rows: number
  summary: { key: string; value: string }[]
}

export interface InsightSearchExtra {
  headline: string
  tone: string
  query: string
  terms: string[]
  total: number
  returned: number
  hasMore: boolean
  empty: boolean
  score: string
  totalLabel: string
  ops: number
  sort: string
  matched: number
  summary: { key: string; value: string }[]
}

export interface InsightMemoryCtx {
  headline: string
  tone: string
  icon: string
  fenced: number
  notes: number
  hidden: number
  preview: string
  block: string
  summary: { key: string; value: string }[]
}

export interface InsightApiError {
  headline: string
  tone: string
  icon: string
  class: string
  classLabel: string
  status: string
  retryable: boolean
  streamParse: boolean
  network: boolean
  samples: number
  preview: string
  summary: { key: string; value: string }[]
}

export interface InsightHistory {
  headline: string
  tone: string
  messages: number
  commentary: number
  finals: number
  withheld: number
  preview: string
  visible: number
  summary: { key: string; value: string }[]
}

export interface InsightReview {
  headline: string
  tone: string
  mode: string
  modeIcon: string
  maxAge: number
  settled: boolean
  live: number
  queued: number
  dispatchable: string[]
  pollMs: number
  idle: string
  summary: { key: string; value: string }[]
}

export interface InsightBlueprint {
  headline: string
  tone: string
  template: string
  cron: string
  missing: string[]
  slots: number
  schedule: string
  slash: string
  deeplink: string
  time: string | null
  valid: boolean
  summary: { key: string; value: string }[]
}

export interface InsightStream {
  headline: string
  tone: string
  held: number
  consumers: number
  chunks: number
  remaining: string
  writer: string
  summary: { key: string; value: string }[]
}

export interface InsightI18n {
  headline: string
  tone: string
  code: string
  native: string
  english: string
  intl: string
  week: number
  weekLabel: string
  script: string
  direction: string
  rtl: boolean
  plural: string
  pluralFrom: string
  categories: string[]
  locales: number
  summary: { key: string; value: string }[]
}

export interface InsightQuota {
  headline: string
  tone: string
  icon: string
  usedPct: number
  remaining: number
  reset: string
  resetPhrase: string
  depleted: boolean
  low: boolean
  scope: string
  scopeIcon: string
  status: string
  windows: number
  bpFull: number
  summary: { key: string; value: string }[]
}

export interface InsightAppearance {
  headline: string
  tone: string
  preference: string
  appearance: string
  icon: string
  background: string
  text: string
  foreground: string
  accent: string
  radius: string
  bodySize: number
  bodyLine: number
  fontScale: number
  maxScale: number
  botColor: string
  summary: { key: string; value: string }[]
}

export interface InsightConnState {
  headline: string
  tone: string
  selected: string
  state: string
  connected: number
  channels: number
  stale: number
  backoff: number
  icon: string
  summary: { key: string; value: string }[]
}

export interface InsightEval {
  headline: string
  tone: string
  score: number
  verdict: string
  threshold: number
  samples: number
  grade: string
  icon: string
  summary: { key: string; value: string }[]
}

export interface InsightSearch {
  headline: string
  tone: string
  query: string
  hits: number
  filtered: number
  score: number
  empty: boolean
  icon: string
  summary: { key: string; value: string }[]
}

export interface InsightMailText {
  headline: string
  tone: string
  address: string
  mailbox: string
  domain: string
  valid: boolean
  keys: number
  addresses: number
  rows: number
  columns: number
  cut: boolean
  maxBody: number
  maxRows: number
  maxValue: number
  preview: string
  summary: { key: string; value: string }[]
}

export interface InsightNotify {
  headline: string
  tone: string
  state: string
  stateIcon: string
  marker: string
  diagnostic: number
  freeform: number
  delivered: number
  failed: number
  muted: boolean
  maxOutput: number
  maxAttempts: number
  floodDefault: number
  floodCap: number
  retryDelay: number
  obligation: string
  summary: { key: string; value: string }[]
}

export interface InsightMarkdown {
  headline: string
  tone: string
  preview: string
  blocks: number
  links: number
  mentions: number
  wide: boolean
  heading: string
  summary: { key: string; value: string }[]
}

export interface InsightLocalFmt {
  headline: string
  tone: string
  locale: string
  clock: string
  day: string
  weekday: string
  shortDate: string
  month: string
  relative: string
  timeAgo: string
  count: string
  tokens: string
  spend: string
  budget: string
  ordinal: string
  summary: { key: string; value: string }[]
}

export interface InsightTextFmt {
  headline: string
  tone: string
  slug: string
  handle: string
  excerpt: string
  validEmails: number
  invalidEmails: number
  hidden: number
  passwordLike: number
  typoFix: string
  summary: { key: string; value: string }[]
}

export interface InsightAgentesChat {
  headline: string
  window: string
  windowIcon: string
  windowTone: string
  used: string
  percent: number
  auto: string
  autoTone: string
  autoEfforts: string[]
  timeout: number
  placeKept: number
  groupWindow: number
  summary: { key: string; value: string }[]
}

export interface InsightOpenBot {
  headline: string
  tone: string
  engine: string
  model: string
  effort: string
  effortIcon: string
  effortTone: string
  route: string
  routeIcon: string
  plan: boolean
  thread: string
  responsesApi: boolean
  summary: { key: string; value: string }[]
}

export interface InsightOpenDots {
  headline: string
  container: string
  valid: boolean
  delivery: boolean
  deliveryError: string
  learningIcon: string
  learningTone: string
  internal: number
  scheduledLabel: string
  voiceLabel: string
  summary: { key: string; value: string }[]
}

export interface InsightContext {
  headline: string
  page: string
  screenshots: string
  pageKeep: number
  screenshotKeep: number
  staleMin: number
  pageNote: string
  screenshotNote: string
  pruned: string
  tone: string
  summary: { key: string; value: string }[]
}

export interface InsightLiveness {
  headline: string
  tone: string
  state: string
  icon: string
  active: boolean
  age: string
  generation: number
  heartbeat: number
  due: boolean
  outcome: string
  outcomeIcon: string
  outcomeTone: string
  summary: { key: string; value: string }[]
}

export interface InsightDictation {
  headline: string
  tone: string
  engine: string
  engineIcon: string
  engineTone: string
  model: string
  language: string
  supported: boolean
  needsCommit: boolean
  commitMs: number
  count: string
  summary: { key: string; value: string }[]
}

export interface InsightAccess {
  mode: string
  modeIcon: string
  modeTone: string
  canWrite: boolean
  form: boolean
  count: string
  collections: { name: string; valid: boolean }[]
  invalid: string[]
  routing: string
  routingIcon: string
  routingTone: string
  liveName: string
  summary: { key: string; value: string }[]
}

export interface InsightBlocks {
  headline: string
  count: string
  said: number
  work: number
  workOnly: boolean
  quiet: boolean
  origin: string
  originIcon: string
  summary: { key: string; value: string }[]
  blocks: { kind: string; text: string; icon: string; tone: string; says: boolean }[]
}

export interface InsightDirectory {
  headline: string
  tone: string
  total: string
  ready: number
  unread: number
  busy: number
  percent: number
  bar: string
  directory: string
  email: string
  routable: boolean
  routeIcon: string
  routeTone: string
  reason: string
  summary: { key: string; value: string }[]
  integrations: { id: string; name: string; endpoint: boolean; header: string }[]
}

export interface InsightPrompts {
  model: string
  context: string
  price: string
  valid: boolean
  checkIn: string
  zone: string
  clock: string
  watch: string
  length: string
  instruction: string
  summary: { key: string; value: string }[]
  lines: string[]
}

export interface InsightFresh {
  agent: string
  deployment: string
  language: string
  receipt: string
  profile: string
  summary: { key: string; value: string }[]
  titles: { exec: string; write: string }
  resources: { path: string; kind: string; script: boolean; reference: boolean; asset: boolean }[]
}

export interface InsightAgentProfile {
  headline: string
  label: string
  tone: string
  score: number
  account: string
  accountIcon: string
  accountTone: string
  mode: string
  modeIcon: string
  modeTone: string
  fast: boolean
  fastIcon: string
  fastTone: string
  catalog: string
  summary: { key: string; value: string }[]
  lines: { id: string; label: string; detail: string; icon: string; tone: string; set: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightConversation {
  headline: string
  tone: string
  line: string
  total: string
  entries: number
  dominant: string
  workHeavy: boolean
  userLed: boolean
  repliesPerMessage: number
  stepsPerMessage: number
  summary: { key: string; value: string }[]
  kinds: { kind: string; label: string; count: number; icon: string; tone: string; percent: number; bar: string }[]
}

export interface InsightFailures {
  headline: string
  tone: string
  total: string
  refusals: number
  rate: number
  network: number
  summary: { key: string; value: string }[]
  categories: { kind: string; count: number; icon: string; tone: string; percent: number; bar: string }[]
  items: { name: string; kind: string; reason: string; age: string; icon: string; tone: string }[]
}

export interface InsightApprovals {
  headline: string
  tone: string
  total: string
  waiting: number
  urgent: number
  oldest: string
  bar: string
  summary: { key: string; value: string }[]
  items: { id: string; title: string; detail: string; age: string; icon: string; tone: string; urgent: boolean }[]
}

export interface InsightTimezone {
  headline: string
  tone: string
  local: string
  primary: string
  zones: number
  schedules: string
  multi: boolean
  remote: boolean
  summary: { key: string; value: string }[]
  all: { name: string; label: string; icon: string; tone: string; count: number; local: boolean; percent: number; bar: string }[]
  remoteList: { label: string; count: number }[]
}

export interface InsightDigest {
  headline: string
  oneLine: string
  label: string
  tone: string
  score: number
  areas: string
  onTrack: number
  attention: number
  summary: { key: string; value: string }[]
  highlights: { id: string; label: string; value: string; icon: string; tone: string }[]
  stats: { id: string; label: string; value: string; icon: string; tone: string }[]
}

export interface InsightAdvice {
  headline: string
  label: string
  tone: string
  score: number
  total: string
  urgent: number
  summary: { key: string; value: string }[]
  items: {
    id: string; title: string; detail: string; icon: string; tone: string;
    priority: number; priorityLabel: string; priorityIcon: string; priorityTone: string
  }[]
}

export interface InsightSession {
  headline: string
  label: string
  tone: string
  score: number
  session: string
  sessionIcon: string
  sessionTone: string
  revision: string
  unread: string
  bar: string
  deleted: boolean
  summary: { key: string; value: string }[]
  lines: { id: string; label: string; detail: string; icon: string; tone: string; ok: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightWorkspace {
  headline: string
  label: string
  tone: string
  score: number
  folder: string
  folderIcon: string
  folderTone: string
  set: number
  summary: { key: string; value: string }[]
  lines: { id: string; label: string; detail: string; icon: string; tone: string; set: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightMemory {
  headline: string
  label: string
  tone: string
  score: number
  shared: string
  sharedIcon: string
  sharedTone: string
  sharedDetail: string
  harness: boolean
  harnessIcon: string
  harnessTone: string
  skills: number
  on: number
  hasAny: boolean
  summary: { key: string; value: string }[]
  lines: { id: string; title: string; detail: string; icon: string; tone: string; on: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightTuning {
  headline: string
  tone: string
  count: string
  total: number
  on: number
  off: number
  fast: boolean
  effort: string
  effortIcon: string
  reasoning: boolean
  summary: { key: string; value: string }[]
  options: { key: string; title: string; value: string; icon: string; tone: string }[]
  enabled: { title: string; value: string; icon: string }[]
}

export interface InsightConnectors {
  headline: string
  tone: string
  total: number
  distinct: number
  duplicates: string[]
  chat: boolean
  mail: boolean
  code: boolean
  money: boolean
  summary: { key: string; value: string }[]
  categories: { kind: string; count: number; icon: string; tone: string; percent: number; bar: string }[]
  connectors: { name: string; category: string; icon: string; tone: string; detail: string }[]
}

export interface InsightIdentity {
  name: string
  headline: string
  tone: string
  band: string
  bandIcon: string
  bandTone: string
  section: string
  mode: string
  rank: number
  color: string
  colorIcon: string
  shape: string
  look: string
  visible: boolean
  score: number
  count: string
  summary: { key: string; value: string }[]
  traits: { id: string; label: string; detail: string; icon: string; tone: string; on: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightResilience {
  headline: string
  label: string
  tone: string
  score: number
  bar: string
  chain: string
  total: number
  hasChain: boolean
  hasOverride: boolean
  customCommands: number
  selfFallbacks: boolean
  switches: { label: string; on: boolean }[]
  summary: { key: string; value: string }[]
  fallbacks: { backend: string; model: string; command: string; label: string; icon: string; tone: string }[]
}

export interface InsightTrust {
  mode: string
  modeLabel: string
  modeIcon: string
  modeTone: string
  modeDetail: string
  score: number
  tone: string
  label: string
  headline: string
  total: number
  countLabel: string
  broad: number
  command: number
  hasDeny: boolean
  hasBroadAllow: boolean
  asksForEverything: boolean
  decisions: { decision: string; count: number }[]
  summary: { key: string; value: string }[]
  rules: { pattern: string; kind: string; decision: string; icon: string; tone: string; broad: boolean }[]
}

export interface InsightLibrary {
  headline: string
  tone: string
  count: string
  total: number
  distinct: number
  duplicates: string[]
  hasScript: boolean
  hasReference: boolean
  hasAsset: boolean
  summary: { key: string; value: string }[]
  kinds: { kind: string; count: number; icon: string; tone: string; percent: number; bar: string }[]
  skills: { name: string; kind: string; icon: string; tone: string; detail: string }[]
}

export interface InsightRoutineSummary {
  count: string
  active: number
  paused: number
  scheduled: number
  activePercent: number
  bar: string
  next: string
  mix: string
  clock: boolean
  event: boolean
  allScheduled: boolean
  headline: string
  tone: string
  summary: { key: string; value: string }[]
  soonest: { id: string; name: string; enabled: boolean; trigger: string; triggerIcon: string; nextIn: string; stateIcon: string; stateTone: string }[]
  pausedList: { id: string; name: string }[]
}

export interface InsightWeek {
  headline: string
  tone: string
  verdict: string
  total: number
  totalLabel: string
  average: number
  peak: { label: string; count: number } | null
  quietDays: number
  activeStreak: number
  quietStreak: number
  aboveAverage: number
  change: number
  perfectAttendance: boolean
  grew: boolean
  trend: { kind: string; label: string; icon: string; tone: string }
  top: { label: string; count: number; bar: string }[]
  quiet: { label: string; count: number; bar: string }[]
  days: { key: string; label: string; count: number }[]
}

export interface InsightProfile {
  headline: string
  enabled: number
  total: number
  missing: number
  coverage: number
  bar: string
  nextUp: { title: string; icon: string }[]
  caps: { id: string; title: string; detail: string; icon: string; tone: string; enabled: boolean; stateIcon: string; stateTone: string }[]
}

export interface InsightHealth {
  score: number
  label: string
  tone: string
  headline: string
  blocking: boolean
  errors: number
  warnings: number
  counts: { severity: string; count: number }[]
  checks: { id: string; title: string; detail: string; severity: string; tone: string; icon: string }[]
}

export interface InsightActivity {
  headline: string
  steps: number
  errors: number
  dominant: string
  span: string
  total: number
  counts: { kind: string; count: number; percent: number }[]
  groups: { kind: string; label: string; icon: string; tone: string; count: number }[]
  items: { text: string; detail: string; status: string; icon: string; tone: string }[]
  days: { day: string; label: string; count: number; width: number }[]
}

export interface InsightRoutine {
  id: string
  name: string
  enabled: boolean
  schedules: string[]
  nextIn: string | null
  nextInMs: number | null
}

export interface BotInsights {
  botId: string
  description: string
  model: string
  provider: string | null
  recentWork: string[]
  activity: InsightActivity
  health: InsightHealth
  profile: InsightProfile
  week: InsightWeek
  routineSummary: InsightRoutineSummary
  library: InsightLibrary
  trust: InsightTrust
  resilience: InsightResilience
  identity: InsightIdentity
  connectors: InsightConnectors
  tuning: InsightTuning
  memory: InsightMemory
  workspace: InsightWorkspace
  session: InsightSession
  advice: InsightAdvice
  digest: InsightDigest
  timezone: InsightTimezone
  approvals: InsightApprovals
  failures: InsightFailures
  conversation: InsightConversation
  agent: InsightAgentProfile
  fresh: InsightFresh
  prompts: InsightPrompts
  directory: InsightDirectory
  blocks: InsightBlocks
  access: InsightAccess
  dictation: InsightDictation
  liveness: InsightLiveness
  context: InsightContext
  opendots: InsightOpenDots
  openbot: InsightOpenBot
  agenteschat: InsightAgentesChat
  textfmt: InsightTextFmt
  localfmt: InsightLocalFmt
  markdown: InsightMarkdown
  notify: InsightNotify
  mailtext: InsightMailText
  connstate: InsightConnState
  eval: InsightEval
  search: InsightSearch
  appearance: InsightAppearance
  quota: InsightQuota
  i18n: InsightI18n
  stream: InsightStream
  blueprint: InsightBlueprint
  review: InsightReview
  history: InsightHistory
  apierror: InsightApiError
  memoryctx: InsightMemoryCtx
  searchextra: InsightSearchExtra
  evalextra: InsightEvalExtra
  connextra: InsightConnExtra
  shortcuts: InsightShortcuts
  palette: InsightPalette
  picker: InsightPicker
  contextselect: InsightContextSelect
  mdtables: InsightMdTables
  contextpin: InsightContextPin
  verify: InsightVerify
  autofill: InsightAutofill
  rrule: InsightRrule
  iteration: InsightIteration
  approvalrules: InsightApprovalRules
  brainpicker: InsightBrainPicker
  engine: InsightEngine
  accounts: InsightAccounts
  plans: InsightPlans
  providers: InsightProviders
  avatar: InsightAvatar
  secretcleanup: InsightSecretCleanup
  toolreplay: InsightToolReplay
  vault: InsightVault
  devices: InsightDevices
  noai: InsightNoAi
  missions: InsightMissions
  cmdpolicy: InsightCmdPolicy
  router: InsightRouter
  modelprefs: InsightModelPrefs
  botstore: InsightBotStore
  promptactions: InsightPromptActions
  csiterm: InsightCsiTerm
  plugins: InsightPlugins
  service: InsightService
  draftstash: InsightDraftStash
  layout: InsightLayout
  channelaccess: InsightChannelAccess
  work: InsightWork
  contextblocks: InsightContextBlocks
  toollabels: InsightToolLabels
  mail: InsightMail
  media: InsightMedia
  replypolicy: InsightReplyPolicy
  notices: InsightNotices
  github: InsightGithub
  aurora: InsightAurora
  whatsapp: InsightWhatsapp
  coucoumail: InsightCoucouMail
  pills: InsightPills
  coucoushortcuts: InsightCoucouShortcuts
  islandlayout: InsightIslandLayout
  recap: InsightRecap
  whatsnew: InsightWhatsNew
  mochidesktop: InsightMochiDesktop
  spotify: InsightSpotify
  anim: InsightAnim
  closed: InsightClosed
  plan: InsightPlan
  diff: InsightDiff
  launch: InsightLaunch
  state: InsightState
  phonechat: InsightPhoneChat
  updatestate: InsightUpdateState
  settingssearch: InsightSettingsSearch
  fsm: InsightFsm
  hooks: InsightHooks
  islandagents: InsightIslandAgents
  wardrobe: InsightWardrobe
  greeting: InsightGreeting
  pillcolors: InsightPillColors
  calendar: InsightCalendar
  keycombos: InsightKeyCombos
  uploadseq: InsightUploadSeq
  subscriptions: InsightSubscriptions
  sounds: InsightSounds
  frames: InsightFrames
  sharecard: InsightShareCard
  recapphone: InsightRecapPhone
  ticker: InsightTicker
  minibots: InsightMiniBots
  planpills: InsightPlanPills
  uploadcanvas: InsightUploadCanvas
  fonts: InsightFonts
  hubthemes: InsightHubThemes
  desktopframes: InsightDesktopFrames
  viewrules: InsightViewRules
  flow: InsightFlow
  integrationcards: InsightIntegrationCards
  forgecard: InsightForgeCard
  whatsnewview: InsightWhatsNewView
  calendardetail: InsightCalendarDetail
  liveframes: InsightLiveFrames
  appaccounts: InsightAppAccounts
  mcpbridge: InsightMcpBridge
  pcmaudio: InsightPcmAudio
  authreturn: InsightAuthReturn
  diffcard: InsightDiffCard
  cloudcache: InsightCloudCache
  ogg: InsightOgg
  mailplan: InsightMailPlan
  credit: InsightCredit
  analytics: InsightAnalytics
  cloudfiles: InsightCloudFiles
  cloudpages: InsightCloudPages
  appsdir: InsightAppsDir
  devicelogin: InsightDeviceLogin
  mochigeometry: InsightMochiGeometry
  cloudexport: InsightCloudExport
  appupdate: InsightAppUpdate
  updateresume: InsightUpdateResume
  characters: InsightCharacters
  agentinput: InsightAgentInput
  agentsetup: InsightAgentSetup
  botscreens: InsightBotScreens
  backups: InsightBackups
  backupfile: InsightBackupFile
  botbundle: InsightBotBundle
  telegramshared: InsightTelegram
  agentcursor: InsightAgentCursor
  acpregistry: InsightAcpRegistry
  skilllibrary: InsightSkillLibrary
  filestore: InsightFileStore
  planlimits: InsightPlanLimits
  loginscopes: InsightLoginScopes
  osnotices: InsightOsNotices
  phonepush: InsightPhonePush
  usagelogs: InsightUsageLogs
  usagedb: InsightUsageDb
  usagesources: InsightUsageSources
  chatgoals: InsightChatGoals
  handoffs: InsightHandoffs
  todaydigest: InsightTodayDigest
  docmake: InsightDocMake
  worknotes: InsightWorkNotes
  docsheets: InsightDocSheets
  sidethreads: InsightSideThreads
  slidelayout: InsightSlideLayout
  docblocks: InsightDocBlocks
  voicetext: InsightVoiceText
  msgsearch: InsightMessageSearch
  agentprofiles: InsightAgentProfiles
  teachsteps: InsightTeach
  freeday: InsightFreeDay
  tailnet: InsightTailnet
  powerlid: InsightPowerLid
  inputsteps: InsightInputSteps
  mcpremote: InsightMcpRemote
  composio: InsightComposio
  computerrules: InsightComputerRules
  storage: InsightStorage
  groups: InsightGroups
  focusedwindow: InsightFocusedWindow
  agentupdates: InsightAgentUpdates
  directapps: InsightDirectApps
  pairgrants: InsightPairGrants
  outsideapi: InsightOutsideApi
  linkedcomputer: InsightLinkedComputer
  screencontrol: InsightScreenControl
  windowrows: InsightWindowRows
  memoryembed: InsightMemoryEmbed
  modelcatalog: InsightModelCatalog
  globaldefaults: InsightGlobalDefaults
  dictationflow: InsightDictationFlow
  voicefollow: InsightVoiceFollowup
  releasepick: InsightReleasePick
  focusclock: InsightFocusClock
  dictationkeys: InsightDictationKeys
  pillsessions: InsightPillSessions
  dictationstats: InsightDictationStats
  dictationlanes: InsightDictationLanes
  echofilter: InsightEchoFilter
  mailtriage: InsightMailTriage
  islandplacement: InsightIslandPlacement
  focusdisplay: InsightFocusDisplay
  voicepick: InsightVoicePick
  linkadmission: InsightLinkAdmission
  linkprotocol: InsightLinkProtocol
  sessionboard: InsightSessionBoard
  turnend: InsightTurnEnd
  wakephrase: InsightWakePhrase
  energyvad: InsightEnergyVad
  transcriptlog: InsightTranscriptLog
  entityresolve: InsightEntityResolve
  voiceintents: InsightVoiceIntents
  captionbox: InsightCaptionBox
  questionqueue: InsightQuestionQueue
  approvalqueue: InsightApprovalQueue
  shortcutspecs: InsightShortcutSpecs
  workstreak: InsightWorkStreak
  claudehost: InsightClaudeHost
  launchscript: InsightLaunchScript
  settingsfile: InsightSettingsFile
  contributions: InsightContributions
  pulseevents: InsightPulseEvents
  phoneinstructions: InsightPhoneInstructions
  notebuilder: InsightNoteBuilder
  stripebalance: InsightStripeBalance
  nowplayingbar: InsightNowPlayingBar
  clipboardpaste: InsightClipboardPaste
  inboxsweep: InsightInboxSweep
  cryptoquotes: InsightCryptoQuotes
  portfolio: InsightPortfolio
  spotlightindex: InsightSpotlightIndex
  turnarchive: InsightTurnArchive
  agentbackdrop: InsightAgentBackdrop
  servicedetail: InsightServiceDetail
  servicesnapshot: InsightServiceSnapshot
  phonenotify: InsightPhoneNotify
  liveactivity: InsightLiveActivity
  notesummary: InsightNoteSummary
  notecorrect: InsightNoteCorrect
  flowhistory: InsightFlowHistory
  cleanup: InsightCleanup
  insightbars: InsightChartBars
  flowsettings: InsightFlowSettings
  dictionary: InsightDictionary
  mochitroupe: InsightMochiTroupe
  pillframe: InsightPillFrame
  modeldownload: InsightModelDownload
  flowlanguages: InsightFlowLanguages
  voicemail: InsightVoiceMail
  voicetopics: InsightVoiceTopics
  voiceanswer: InsightVoiceAnswer
  voicesettings: InsightVoiceSettings
  turnsnapshot: InsightTurnSnapshot
  voiceparse: InsightVoiceParse
  voiceweb: InsightVoiceWeb
  whatsappgateway: InsightWhatsappGateway
  whatsapprest: InsightWhatsappRest
  hubpages: InsightHubPages
  phoneactions: InsightPhoneActions
  chatpull: InsightChatPull
  applinks: InsightAppLinks
  typescale: InsightTypeScale
  picturezoom: InsightPictureZoom
  humancheck: InsightHumanCheck
  messagereceipts: InsightMessageReceipts
  chatlook: InsightChatLook
  wallpaper: InsightWallpaper
  canvascamera: InsightCanvasCamera
  sheetcamera: InsightSheetCamera
  serverplaces: InsightServerPlaces
  conversations: InsightConversations
  skyfield: InsightSkyField
  canvasboard: InsightCanvasBoard
  livetalk: InsightLiveTalk
  fileview: InsightFileView
  slidedeck: InsightSlideDeck
  calendarpager: InsightCalendarPager
  connectorgallery: InsightConnectorGallery
  vaultshelf: InsightVaultShelf
  routineboard: InsightRoutineBoard
  settingsboard: InsightSettingsBoard
  chatrows: InsightChatRows
  yousky: InsightYouSky
  dashboardboard: InsightDashboardBoard
  videocontrols: InsightVideoControls
  issueboard: InsightIssueBoard
  voicegesture: InsightVoiceGesture
  codesessions: InsightCodeSessions
  screenviewport: InsightScreenViewport
  memberinvites: InsightMemberInvites
  dockplaces: InsightDockPlaces
  reminders: InsightReminders
  wiki: InsightWiki
  constellation: InsightConstellation
  accountform: InsightAccountForm
  colorpick: InsightColorPick
  agentedit: InsightAgentEdit
  dashboardkinds: InsightDashboardKinds
  teamboard: InsightTeamBoard
  sheetedit: InsightSheetEdit
  devicenotices: InsightDeviceNotices
  presence: InsightPresence
  docedit: InsightDocEdit
  liveroom: InsightLiveRoom
  liveroutes: InsightLiveRoutes
  toolreview: InsightToolReview
  chatpeek: InsightChatPeek
  waitingnow: InsightWaitingNow
  authinvites: InsightAuthInvites
  chatsarrange: InsightChatsArrange
  teamlines: InsightTeamLines
  signinsteps: InsightSignInSteps
  pickersections: InsightPickerSections
  missiontrack: InsightMissionTrack
  pixelstrips: InsightPixelStrips
  importphone: InsightImportPhone
  taskmanager: InsightTaskManager
  approvalcard: InsightApprovalCard
  artifacts: InsightArtifacts
  liveblocks: InsightLiveBlocks
  fencedblocks: InsightFencedBlocks
  billingplans: InsightBillingPlans
  appshell: InsightAppShell
  chatnotices: InsightChatNotices
  storagescopes: InsightStorageScopes
  chatreach: InsightChatReach
  chatcomposer: InsightChatComposer
  usagelimits: InsightUsageLimits
  approvalwords: InsightApprovalWords
  errorfacts: InsightErrorFacts
  machinesetup: InsightMachineSetup
  listslimits: InsightListsLimits
  auditrows: InsightAuditRows
  skilllinks: InsightSkillLinks
  computerentry: InsightComputerEntry
  clientvitals: InsightClientVitals
  accesslevels: InsightAccessLevels
  appclients: InsightAppClients
  agentwork: InsightAgentWork
  agentowners: InsightAgentOwners
  approvalreview: InsightApprovalReview
  machineoutages: InsightMachineOutages
  routineview: InsightRoutineView
  deletion: InsightDeletion
  computerqueue: InsightComputerQueue
  agentbrain: InsightAgentBrain
  longwork: InsightLongWork
  righthand: InsightRightHand
  onboarding: InsightOnboarding
  rolesmatrix: InsightRolesMatrix
  audience: InsightAudienceView
  timeline: InsightTimeline
  threadranges: InsightThreadRanges
  voicenotes: InsightVoiceNotes
  quotepassages: InsightQuotePassages
  channelrefs: InsightChannelRefs
  linkpills: InsightLinkPills
  msgmarks: InsightMessageMarks
  consultations: InsightConsultations
  chartspec: InsightChartSpec
  choicecards: InsightChoiceCards
  recents: InsightRecents
  msglength: InsightMessageLength
  scopegroups: InsightScopeGroups
  guards: InsightGuards
  tablecells: InsightTableCells
  msrefs: InsightMessageRefs
  retries: InsightRetries
  routines: InsightRoutine[]
  usage: {
    used: number
    usedText: string
    limit: number | null
    resetsAt: number | null
  }
  skills: {
    total: number
    resources: Record<string, number>
  }
}
