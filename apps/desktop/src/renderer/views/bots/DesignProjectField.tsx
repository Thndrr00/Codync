import { useEffect, useState } from 'react'
import { designProjectsOf, type DesignProject } from '@shared/design'
import { ChoicePicker } from '../../components/Controls'
import { useStore } from '../../store/context'
import { Field } from './parts'

/**
 * The OpenDesign project a bot's visual work reads: its live files, not an export. Hidden
 * when this computer has no design source or it lists no project.
 */
export function DesignProjectField({ value, onChange }: { value: string | null; onChange: (id: string | null) => void }) {
  const store = useStore()
  const [projects, setProjects] = useState<DesignProject[]>([])

  useEffect(() => {
    let active = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<unknown>('designProjects', {})
        if (active) setProjects(designProjectsOf(answer))
      } catch {
        // No design source on this computer (or an older host), or OpenDesign isn't answering: the row stays out.
      }
    })()
    return () => {
      active = false
    }
  }, [store])

  if (projects.length === 0) return null
  // A project that is set but not listed (the source isn't connected now) stays pickable.
  const choices = value && !projects.some((project) => project.id === value) ? [...projects, { id: value, name: value }] : projects
  return (
    <Field label="OpenDesign project" detail="The OpenDesign project its artifacts, slides and emails read from your computer. Clear it for none.">
      <ChoicePicker
        selection={value ?? ''}
        options={[{ id: '', label: 'None' }, ...choices.map((project) => ({ id: project.id, label: project.name }))]}
        onChange={(id) => onChange(id || null)}
      />
    </Field>
  )
}
