import { useEffect, useState } from 'react'
import { DEFAULT_IMAGE_MODEL, DEFAULT_IMAGE_URL, type ImageProvider } from '@shared/image-provider'
import { hasAudioProvider } from '@shared/audio-provider'
import { Button, CardForm, CardSection, Spinner } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { AudioProviderSettings } from './AudioProviderSettings'
import { ImagePromptSheet } from './ImagePromptSheet'
import { hasDesignPrompts } from './image-prompts'
import { errorText, thisMac } from './parts'

/** The OpenAI-compatible endpoint a bot's `generate_image` goes through, and the key this computer keeps. */
export function ImageGenerationSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`Image generation is kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ImageGenerationSettingsBody />
    </StoreContext.Provider>
  )
}

function ImageGenerationSettingsBody() {
  const store = useStore()
  const tr = useTr()
  const [provider, setProvider] = useState<ImageProvider | null>(null)
  const [endpoint, setEndpoint] = useState(DEFAULT_IMAGE_URL)
  const [model, setModel] = useState(DEFAULT_IMAGE_MODEL)
  const [key, setKey] = useState('')
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [prompts, setPrompts] = useState(false)
  const hostVersion = store.hello?.version

  // The key never comes back, so the endpoint and model are the parts to fill in again.
  useEffect(() => {
    let active = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<ImageProvider>('imageProvider', {})
        if (!active) return
        setProvider(answer)
        setEndpoint(answer.url || DEFAULT_IMAGE_URL)
        setModel(answer.model || DEFAULT_IMAGE_MODEL)
      } catch (e) {
        if (active) setError(errorText(e))
      } finally {
        if (active) setLoading(false)
      }
    })()
    return () => {
      active = false
    }
  }, [store])

  const configured = provider?.configured === true
  const save = async () => {
    if (!endpoint.trim() || !model.trim() || (!configured && !key.trim())) return
    setBusy(true)
    setError(null)
    try {
      const saved = await (await store.ready()).call<ImageProvider>(
        'setImageProvider',
        { url: endpoint.trim(), model: model.trim(), ...(key.trim() ? { key: key.trim() } : {}) },
        30_000,
      )
      setProvider(saved)
      setEndpoint(saved.url || endpoint.trim())
      setModel(saved.model || model.trim())
      setKey('')
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const status = loading ? tr('Checking…') : configured ? tr('Configured') : tr('Not configured')
  return (
    <>
      <CardForm>
        <CardSection
          title="Image generation"
          footer="An OpenAI-compatible images/generations endpoint, used when a bot makes a picture. Its key stays in this computer's credential vault; Codync never sends it anywhere else."
        >
          <HStack gap={8} className="settings-row">
            {loading ? <Spinner size={12} /> : null}
            <Text role="status" tone={configured ? 'text' : 'secondary'} grow>
              {status}
            </Text>
          </HStack>
          <VStack gap={6} className="settings-stack">
            <Field
              label="Endpoint"
              value={endpoint}
              onChange={setEndpoint}
              placeholder="https://api.openai.com/v1"
              mono
            />
            <Field label="Model" value={model} onChange={setModel} placeholder="gpt-image-1" mono />
            <Field
              label="API key"
              secret
              value={key}
              onChange={setKey}
              placeholder="The key from your image provider"
            />
            <HStack gap={8}>
              <Button disabled={busy || !endpoint.trim() || !model.trim() || (!configured && !key.trim())} onClick={() => void save()}>
                {busy ? tr('Saving…') : tr('Save')}
              </Button>
              {configured ? <Text size="caption" tone="tertiary">{tr('Leave the key empty to keep the one saved.')}</Text> : null}
            </HStack>
          </VStack>
          {error ? <ErrorText text={error} /> : null}
        </CardSection>
        {hasDesignPrompts(hostVersion) ? (
          <CardSection
            title="Image prompts"
            footer="Briefs for a picture, grouped by category. Copy one and put your subject where [subject] is."
          >
            <HStack gap={8} className="settings-row">
              <Text tone="secondary" grow>{tr('A gallery of ready-made briefs, with the aspect each one asks for.')}</Text>
              <Button kind="secondary" onClick={() => setPrompts(true)}>{tr('Browse prompts')}</Button>
            </HStack>
          </CardSection>
        ) : null}
        {hasAudioProvider(hostVersion) ? <AudioProviderSettings /> : null}
      </CardForm>
      <ImagePromptSheet open={prompts} onClose={() => setPrompts(false)} />
    </>
  )
}
