import { useEffect, useState, type ReactNode } from 'react'
import { artifactProvenanceLine, artifactSlides, type Artifact, type ArtifactCollection, type ArtifactSearchItem, type LibraryItem } from '@shared/artifacts'
import { isImageName, type Attachment, type SharedFile } from '@shared/models'
import { DropdownMenu, IconButton, SearchField, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { Dialog } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { libraryGroups } from '../../lib/library-groups'
import { useTr } from '../../lib/use-language'
import { useScreenViewed } from '../../store/analytics'
import { useStore } from '../../store/context'
import { AttachmentImage, AttachmentViewer, attachmentSymbol, byteCount } from '../thread/Attachments'
import { downloadAction, downloadDetail } from '../thread/FileDownloadCard'
import { ArtifactCollectionSheet } from './ArtifactCollectionSheet'
import { artifactManageItems, artifactShareItems, deleteArtifact, renameArtifact, TitleField } from './ArtifactParts'
import { ArtifactPublicLinkSheet } from './ArtifactPublicLinkSheet'
import { ArtifactVersionsSheet } from './ArtifactVersionsSheet'

/**
 * A chat's Library in its details panel (Grok Bot's): the artifacts its bot made and the files shared in it, newest
 * first, by day. Each opens the way it does in the chat; the search looks through artifacts' words, and collections
 * keep a few together.
 */
export function LibraryView({ botId, openArtifact }: { botId: string; openArtifact: (artifactId: string) => void }) {
  const tr = useTr()
  const store = useStore()
  const [items, setItems] = useState<LibraryItem[]>([])
  const [error, setError] = useState<string | null>(null)
  const [viewing, setViewing] = useState<Attachment | null>(null)
  const [versions, setVersions] = useState<Artifact | null>(null)
  const [sharing, setSharing] = useState<Artifact | null>(null)
  const [deleting, setDeleting] = useState<Artifact | null>(null)
  const [collecting, setCollecting] = useState<Artifact | null>(null)
  const [collections, setCollections] = useState<ArtifactCollection[]>([])
  const [collection, setCollection] = useState<string | null>(null)
  const [query, setQuery] = useState('')
  const [results, setResults] = useState<ArtifactSearchItem[] | null>(null)
  const [searching, setSearching] = useState(false)
  const [exporting, setExporting] = useState<{ done: number; total: number; title: string } | null>(null)
  // A pin, a delete or a restore changes what the computer lists; the Library is read again.
  const [reload, setReload] = useState(0)
  useScreenViewed('library')
  // Read again when the chat gets an artifact card or a file.
  const shared = store.allEntries(botId).filter((e) => e.data.artifact || e.data.files?.length || e.data.attachments?.length).length
  useEffect(() => {
    let live = true
    store.artifacts.library(store.client, botId).then(
      (items) => live && (setItems(items), setError(null)),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    store.artifacts.collections(store.client, botId).then(
      (list) => live && setCollections(list),
      // An older host has no collections; the section stays away.
      () => live && setCollections([]),
    )
    return () => {
      live = false
    }
  }, [store, store.client, botId, shared, reload])
  // The search is read after a pause, so each keystroke doesn't read every artifact on the computer.
  useEffect(() => {
    const text = query.trim()
    if (!text) {
      setResults(null)
      setSearching(false)
      return
    }
    let live = true
    setSearching(true)
    const timer = setTimeout(() => {
      store.artifacts.search(store.client, botId, text).then(
        (found) => live && (setResults(found), setSearching(false)),
        (e: unknown) => live && (setSearching(false), setError(e instanceof Error ? e.message : String(e))),
      )
    }, 220)
    return () => {
      live = false
      clearTimeout(timer)
    }
  }, [query, store, store.client, botId])
  // An artifact deleted from its viewer is gone from the store before this list is read again.
  const known = items.filter((item) => item.kind !== 'artifact' || store.artifacts.byId.has(item.artifact.id))
  const found = new Map((results ?? []).map((result) => [result.artifactId, result]))
  const active = collections.find((entry) => entry.name === collection)
  const searchingNow = query.trim().length > 0
  const shown = known.filter((item) => {
    if (searchingNow) return item.kind === 'artifact' && found.has(item.artifact.id)
    if (active) return item.kind === 'artifact' && active.artifactIds.includes(item.artifact.id)
    return true
  })
  const exportAll = () => {
    const artifacts = known.flatMap((item) => (item.kind === 'artifact' ? [store.artifacts.byId.get(item.artifact.id) ?? item.artifact] : []))
    if (!artifacts.length || exporting) return
    setError(null)
    setExporting({ done: 0, total: artifacts.length, title: artifacts[0].title })
    store.artifacts
      .exportArchive(store.client, artifacts, (done, total, title) => setExporting({ done, total, title }))
      .then((saved) => {
        if (!saved) return
        setReload((n) => n + 1)
      }, (e: unknown) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setExporting(null))
  }
  return (
    <VStack gap={16}>
      <HStack gap={6}>
        <SearchField value={query} onChange={setQuery} prompt="Search artifacts" />
        <DropdownMenu
          className="icon-button"
          title={tr('Library actions')}
          items={() => [
            { title: 'Export all as ZIP', icon: 'archivebox', action: exportAll },
          ]}
        >
          <Icon name="ellipsis" size={14} weight="medium" />
        </DropdownMenu>
      </HStack>
      {exporting ? (
        <VStack gap={4} className="library-export" role="status">
          <Text size="caption2" tone="secondary" truncate>
            {exporting.title ? `${tr('Exporting')} ${exporting.done + 1}/${exporting.total} · ${exporting.title}` : tr('Saving the archive…')}
          </Text>
          <div className="library-export-bar"><span style={{ width: `${Math.round((exporting.done / Math.max(1, exporting.total)) * 100)}%` }} /></div>
        </VStack>
      ) : null}
      {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
      {searching ? <HStack gap={6} className="library-searching"><Spinner size={12} /><Text size="caption2" tone="tertiary">{tr('Searching…')}</Text></HStack> : null}
      {!searchingNow && collections.length ? (
        <section className="details-section">
          <Text className="details-section-title">{tr('Collections')}</Text>
          <VStack gap={6}>
            {collections.map((entry) => (
              <Row
                key={entry.name}
                leading={<Icon name={entry.name === collection ? 'rectangle.stack.fill' : 'rectangle.stack'} size={16} color="var(--secondary)" />}
                trailing={entry.name === collection ? (
                  <IconButton title={tr('Show everything')} icon="xmark" onClick={() => setCollection(null)} />
                ) : undefined}
              >
                <button className="library-row-open" onClick={() => setCollection(entry.name === collection ? null : entry.name)}>
                  <Name name={entry.name} detail={`${entry.artifactIds.length} ${tr('artifacts')}`} />
                </button>
              </Row>
            ))}
          </VStack>
        </section>
      ) : null}
      {shown.length === 0 ? (
        <VStack gap={4} className="outlined-card library-empty">
          <Text size="callout" weight="semibold">
            {searchingNow ? tr('Nothing matches') : active ? tr('This collection is empty') : tr('Library is empty')}
          </Text>
          <Text size="callout" tone="secondary">
            {searchingNow
              ? tr('No artifact in this chat has those words in its title or text.')
              : active
                ? tr('Add artifacts to it from an artifact’s menu.')
                : tr('Artifacts {name} makes and files shared in this chat show here.').replace('{name}', store.bots.get(botId)?.name ?? '')}
          </Text>
        </VStack>
      ) : (
        libraryGroups(shown).map(({ group, items }) => (
          <section key={group} className="details-section">
            <Text className="details-section-title">{tr(group)}</Text>
            <VStack gap={6}>
              {items.map((item) => {
                if (item.kind === 'artifact') {
                  const artifact = store.artifacts.byId.get(item.artifact.id) ?? item.artifact
                  return (
                    <ArtifactRow
                      key={artifact.id}
                      artifact={artifact}
                      snippet={found.get(artifact.id)?.snippet}
                      open={() => openArtifact(artifact.id)}
                      versions={() => setVersions(artifact)}
                      publicLinks={() => setSharing(artifact)}
                      collect={() => setCollecting(artifact)}
                      remove={() => setDeleting(artifact)}
                      onError={setError}
                    />
                  )
                }
                return item.kind === 'file' ? (
                  <FileRow key={item.file.id} entryId={item.entryId} file={item.file} />
                ) : (
                  <AttachmentRow key={item.file.id} botId={botId} file={item.file} view={() => setViewing(item.file)} />
                )
              })}
            </VStack>
          </section>
        ))
      )}
      <AttachmentViewer source={viewing && { file: viewing, botId }} close={() => setViewing(null)} />
      {versions ? <ArtifactVersionsSheet artifact={versions} onClose={() => setVersions(null)} onRestored={() => setReload((n) => n + 1)} /> : null}
      {sharing ? <ArtifactPublicLinkSheet artifact={sharing} onClose={() => setSharing(null)} /> : null}
      {collecting ? (
        <ArtifactCollectionSheet
          artifact={collecting}
          botId={botId}
          collections={collections}
          onClose={() => setCollecting(null)}
          onSaved={(list) => setCollections(list)}
        />
      ) : null}
      <Dialog
        open={deleting !== null}
        title={tr('Delete artifact?')}
        message={tr("Its cards stay in the chat. Its versions go too, and this can't be undone.")}
        onClose={() => setDeleting(null)}
        actions={[
          {
            title: 'Delete artifact',
            destructive: true,
            action: () => {
              const target = deleting
              if (target) deleteArtifact(store, target, setError, () => setReload((n) => n + 1))
            },
          },
        ]}
      />
    </VStack>
  )
}

/** One line of the Library: what it is, its name, and what can be done with it. */
function Row({ leading, children, trailing }: { leading: ReactNode; children: ReactNode; trailing?: ReactNode }) {
  return (
    <HStack gap={4} className="outlined-card library-row">
      <HStack gap={10} grow className="library-row-main">
        <span className="library-row-icon">{leading}</span>
        {children}
      </HStack>
      {trailing}
    </HStack>
  )
}

function ArtifactRow({ artifact, snippet, open, versions, publicLinks, collect, remove, onError }: {
  artifact: Artifact
  /** The line around the search's words, when this row is a result. */
  snippet?: string
  open: () => void
  versions: () => void
  publicLinks: () => void
  collect: () => void
  remove: () => void
  onError: (message: string | null) => void
}) {
  const tr = useTr()
  const store = useStore()
  const [renaming, setRenaming] = useState(false)
  const menu = (
    <DropdownMenu
      className="icon-button library-row-menu"
      title={tr('More actions')}
      items={() => [
        { title: 'Open', icon: 'doc.text', action: open },
        { title: 'Rename artifact', icon: 'pencil', action: () => setRenaming(true) },
        { title: 'Add to collection', icon: 'rectangle.stack.badge.plus', action: collect },
        ...artifactShareItems(store, artifact, onError, { publicLinks }),
        ...artifactManageItems(store, artifact, onError, { versions, remove }),
      ]}
    >
      <Icon name="ellipsis" size={14} weight="medium" />
    </DropdownMenu>
  )
  const icon = <Icon name="chart.bar.doc.horizontal" size={16} color="var(--secondary)" />
  if (renaming) {
    return (
      <Row leading={icon} trailing={menu}>
        <TitleField
          initial={artifact.title}
          className="library-row-field"
          done={(title) => {
            setRenaming(false)
            renameArtifact(store, artifact, title, onError)
          }}
        />
      </Row>
    )
  }
  const provenance = artifactProvenanceLine(artifact.provenance)
  const detail = artifact.kind === 'deck' ? `${tr('Deck')} · ${artifactSlides(artifact).length}` : tr('Artifact')
  return (
    <Row leading={icon} trailing={menu}>
      <button className="library-row-open" onClick={open}>
        <HStack gap={6}>
          {artifact.pinned ? <Icon name="pin.fill" size={11} color="var(--secondary)" title={tr('Pinned')} /> : null}
          <Name name={artifact.title} detail={snippet ? `…${snippet}…` : provenance ?? detail} />
        </HStack>
      </button>
    </Row>
  )
}

/** A file the bot shared: saved like its card in the chat. */
function FileRow({ entryId, file }: { entryId: string; file: SharedFile }) {
  const store = useStore()
  const state = store.fileDownloads.states.get(file.id)
  const busy = state?.kind === 'downloading'
  return (
    <Row
      leading={<Icon name={attachmentSymbol(file.name)} size={16} color="var(--secondary)" />}
      trailing={<IconButton title={downloadAction(state)} icon={busy ? 'xmark' : 'arrow.down.to.line'} onClick={() => (busy ? store.fileDownloads.cancel(file.id) : void store.fileDownloads.save(store.client, entryId, file))} />}
    >
      <Name name={file.name} detail={downloadDetail(state, file)} failed={state?.kind === 'failed'} />
    </Row>
  )
}

/** A file the user sent: an image opens full size, like in the chat. */
function AttachmentRow({ botId, file, view }: { botId: string; file: Attachment; view: () => void }) {
  if (!isImageName(file.name)) {
    return (
      <Row leading={<Icon name={attachmentSymbol(file.name)} size={16} color="var(--secondary)" />}>
        <Name name={file.name} detail={byteCount(file.size)} />
      </Row>
    )
  }
  return (
    <Row leading={<AttachmentImage source={{ file, botId }} fit="icon" />}>
      <button className="library-row-open" onClick={view}>
        <Name name={file.name} detail={byteCount(file.size)} />
      </button>
    </Row>
  )
}

function Name({ name, detail, failed = false }: { name: string; detail: string; failed?: boolean }) {
  return (
    <VStack gap={1} shrink>
      <Text size="callout" truncate title={name}>{name}</Text>
      <Text size="caption2" tone={failed ? 'danger' : 'tertiary'} truncate>{detail}</Text>
    </VStack>
  )
}
