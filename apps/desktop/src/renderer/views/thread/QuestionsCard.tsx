import { useState } from 'react'
import type { ChatQuestion, Entry } from '@shared/models'
import { Button } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStoreRef } from '../../store/context'
import './questions.css'

/** A bot's questions in the chat (`ask_questions`): pick one answer per question, then send them as
 * one message. Once answered, the card shows what the user chose. */
export function QuestionsCard({ entry }: { entry: Entry }) {
  const store = useStoreRef()
  const questions = entry.data.questions ?? []
  const answered = entry.data.status === 'answered'
  const recorded = new Map(
    (entry.data.answers ?? []).map((answer): [string, string] => [answer.id, answer.answer]),
  )
  const [picks, setPicks] = useState<Record<string, string>>({})
  const [others, setOthers] = useState<Record<string, string>>({})
  const [sending, setSending] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const answer = (question: ChatQuestion) => others[question.id]?.trim() || picks[question.id] || ''
  const complete = questions.every((question) => answer(question) !== '')

  const pick = (question: ChatQuestion, option: string) => {
    setPicks((current) => ({ ...current, [question.id]: option }))
    setOthers((current) => {
      const rest = { ...current }
      delete rest[question.id]
      return rest
    })
  }

  const type = (question: ChatQuestion, text: string) => {
    setOthers((current) => ({ ...current, [question.id]: text }))
    if (text.trim()) {
      setPicks((current) => {
        const rest = { ...current }
        delete rest[question.id]
        return rest
      })
    }
  }

  const send = () => {
    if (!complete || sending) return
    setSending(true)
    setError(null)
    const answers = questions.map((question) => ({ id: question.id, answer: answer(question) }))
    void store.answerQuestions(entry, answers).then((problem) => {
      setError(problem)
      setSending(false)
    })
  }

  return (
    <VStack gap={14} className="bubble agent questions-card">
      <HStack gap={8} align="center">
        <Icon name="sparkles" size={14} color="var(--accent)" />
        <Text weight="semibold">A few questions</Text>
      </HStack>
      {questions.map((question) => (
        <VStack key={question.id} gap={8}>
          <Text size="subheadline" tone="text" className="selectable">{question.prompt}</Text>
          {answered ? (
            <Text size="subheadline" weight="medium" tone="secondary">{recorded.get(question.id) ?? 'No answer'}</Text>
          ) : (
            <>
              {question.options.map((option) => (
                <Button
                  key={option}
                  kind={picks[question.id] === option ? 'primary' : 'secondary'}
                  className="questions-choice"
                  aria-pressed={picks[question.id] === option}
                  onClick={() => pick(question, option)}
                >
                  {option}
                </Button>
              ))}
              {question.allowOther ? (
                <input
                  className="questions-other"
                  value={others[question.id] ?? ''}
                  placeholder="Another answer"
                  aria-label={`Another answer for ${question.prompt}`}
                  onChange={(event) => type(question, event.target.value)}
                />
              ) : null}
            </>
          )}
        </VStack>
      ))}
      {!answered ? (
        <Button kind="primary" disabled={!complete || sending} className="questions-send" onClick={send}>
          {sending ? 'Sending…' : 'Send answers'}
        </Button>
      ) : null}
      {error ? <Text size="caption" tone="danger">{error}</Text> : null}
    </VStack>
  )
}
