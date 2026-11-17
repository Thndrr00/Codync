import { Button, CardForm, CardSection } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { modeLabel, scenarioLabel, type DesignTemplate } from './design-templates'

/**
 * A template's page: what the bot makes from it, how it renders, the scenario it serves and the
 * sections it produces in order. "Use template" starts a chat with it and closes Extensions.
 */
export function TemplateSheet({ template, onUse }: { template: DesignTemplate; onUse: () => void }) {
  const tr = useTr()
  return (
    <SheetPage>
      <ModalHeader
        icon="square.on.square"
        title={template.name}
        trailing={<Button onClick={onUse}>{tr('Use template')}</Button>}
      />
      <CardForm>
        <CardSection>
          <Text size="subheadline" tone="secondary">{tr(template.description)}</Text>
        </CardSection>
        <CardSection title={tr('Shape')}>
          <dl className="market-facts">
            <dt>{tr('Renders as')}</dt>
            <dd><Text>{tr(modeLabel(template.mode))}</Text></dd>
            <dt>{tr('Scenario')}</dt>
            <dd><Text>{tr(scenarioLabel(template.scenario))}</Text></dd>
            {template.aspect ? (
              <>
                <dt>{tr('Frame')}</dt>
                <dd><Text>{template.aspect}</Text></dd>
              </>
            ) : null}
            {template.duration ? (
              <>
                <dt>{tr('Length')}</dt>
                <dd><Text>{`${template.duration.min}–${template.duration.max} ${tr('seconds')}`}</Text></dd>
              </>
            ) : null}
          </dl>
        </CardSection>
        <CardSection title={tr('Outline')} footer={tr('The sections the bot makes, in order.')}>
          <ol className="market-steps">
            {template.outline.map((step, index) => (
              <li key={index}><Text size="subheadline">{tr(step)}</Text></li>
            ))}
          </ol>
        </CardSection>
      </CardForm>
    </SheetPage>
  )
}
