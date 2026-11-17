package com.codync.android

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.DesignTemplate
import com.codync.android.design.*

// A template's page (iOS `TemplateSheet`): what the bot makes from it, how it renders, the scenario it serves and
// the sections it produces in order. "Use template" starts a chat with it and closes Extensions.

@Composable internal fun TemplateSheet(template: DesignTemplate, onUse: () -> Unit) {
    Column(Modifier.fillMaxSize().background(Palette.background)) {
        ModalHeader(template.name) {
            PrimaryButton(action = onUse, label = { Text(tr("Use template"), maxLines = 1) })
        }
        CardForm(Modifier.weight(1f)) {
            CardSection {
                row { Text(tr(template.description), style = Type.subheadline, color = Palette.secondary) }
            }
            CardSection("Shape") {
                row { TemplateFact("Renders as", DesignTemplate.modeLabel(template.mode)) }
                row { TemplateFact("Scenario", DesignTemplate.scenarioLabel(template.scenario)) }
                template.aspect?.let { aspect -> row { TemplateFact("Frame", aspect) } }
                template.duration?.let { length -> row { TemplateFact("Length", "${length.min}–${length.max} ${tr("seconds")}") } }
            }
            CardSection("Outline", footer = "The sections the bot makes, in order.") {
                row {
                    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((index, step) in template.outline.withIndex()) {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Top) {
                                Text("${index + 1}.", style = Type.subheadline, color = Palette.tertiary)
                                Text(tr(step), Modifier.padding(top = 1.dp), style = Type.subheadline, color = Palette.text)
                            }
                        }
                    }
                }
            }
        }
    }
}

/** A label and its value on one line. */
@Composable private fun TemplateFact(label: String, value: String) {
    Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
        Text(tr(label), Modifier.weight(1f), style = Type.body, color = Palette.text)
        Text(tr(value), style = Type.body, color = Palette.secondary)
    }
}
