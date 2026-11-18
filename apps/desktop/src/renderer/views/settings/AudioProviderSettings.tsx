import { useEffect, useState } from 'react'
import { DEFAULT_AUDIO_MODEL, DEFAULT_AUDIO_URL, DEFAULT_AUDIO_VOICE, type AudioProvider } from '@shared/audio-provider'
import { Button, CardSection, Spinner } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { errorText } from './parts'

/**
 * The OpenAI-compatible `audio/speech` endpoint a bot's `generate_audio` goes through, and the key
 * this computer keeps. Empty fields fall back to the image provider's endpoint, model and key.
 */
export function AudioProviderSettings() {
  const tr = useTr()
  const store = useStore()
  const [provider, setProvider] = useState<AudioProvider | null>(null)
  const [endpoint, setEndpoint] = useState(DEFAULT_AUDIO_URL)
  const [model, setModel] = useState(DEFAULT_AUDIO_MODEL)
  const [voice, setVoice] = useState(DEFAULT_AUDIO_VOICE)
  const [key, setKey] = useState('')
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // The key never comes back, so the endpoint, model and voice are the parts to fill in again.
  useEffect(() => {
    let active = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<AudioProvider>('audioProvider', {})
        if (!active) return
        setProvider(answer)
        setEndpoint(answer.url || DEFAULT_AUDIO_URL)
        setModel(answer.model || DEFAULT_AUDIO_MODEL)
        setVoice(answer.voice || DEFAULT_AUDIO_VOICE)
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
    if (!endpoint.trim() || !model.trim() || !voice.trim() || (!configured && !key.trim())) return
    setBusy(true)
    setError(null)
    try {
      const saved = await (await store.ready()).call<AudioProvider>(
        'setAudioProvider',
        {
          url: endpoint.trim(),
          model: model.trim(),
          voice: voice.trim(),
          ...(key.trim() ? { key: key.trim() } : {}),
        },
        30_000,
      )
      setProvider(saved)
      setEndpoint(saved.url || endpoint.trim())
      setModel(saved.model || model.trim())
      setVoice(saved.voice || voice.trim())
      setKey('')
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <CardSection
      title="Audio generation"
      footer="An OpenAI-compatible audio/speech endpoint, used when a bot speaks text. Anything left empty here comes from the image provider above. Its key stays in this computer's credential vault."
    >
      <HStack gap={8} className="settings-row">
        {loading ? <Spinner size={12} /> : null}
        <Text role="status" tone={configured ? 'text' : 'secondary'} grow>
          {loading ? tr('Checking…') : configured ? tr('Configured') : tr('Not configured')}
        </Text>
      </HStack>
      <VStack gap={6} className="settings-stack">
        <Field label="Endpoint" value={endpoint} onChange={setEndpoint} placeholder={DEFAULT_AUDIO_URL} mono />
        <Field label="Model" value={model} onChange={setModel} placeholder={DEFAULT_AUDIO_MODEL} mono />
        <Field label="Voice" value={voice} onChange={setVoice} placeholder={DEFAULT_AUDIO_VOICE} mono />
        <Field label="API key" secret value={key} onChange={setKey} placeholder="The key from your speech provider" />
        <HStack gap={8}>
          <Button
            disabled={busy || !endpoint.trim() || !model.trim() || !voice.trim() || (!configured && !key.trim())}
            onClick={() => void save()}
          >
            {busy ? tr('Saving…') : tr('Save')}
          </Button>
          {configured ? <Text size="caption" tone="tertiary">{tr('Leave the key empty to keep the one saved.')}</Text> : null}
        </HStack>
      </VStack>
      {error ? <ErrorText text={error} /> : null}
    </CardSection>
  )
}
