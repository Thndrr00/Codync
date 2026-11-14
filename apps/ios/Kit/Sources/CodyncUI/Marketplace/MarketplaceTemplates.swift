import CodyncKit
import SwiftUI

// Templates: what the computer lists and where a template's message goes.

extension MarketplaceView {
    /// The templates a search keeps.
    var shownTemplates: [DesignTemplate] {
        let templates = self.templates ?? []
        guard !query.isEmpty else { return templates }
        return templates.filter {
            $0.name.localizedCaseInsensitiveContains(query) || $0.description.localizedCaseInsensitiveContains(query)
                || $0.scenario.localizedCaseInsensitiveContains(query)
        }
    }

    /// Templates by scenario, in the host's order, empty ones left out.
    var groupedTemplates: [(String, [DesignTemplate])] {
        let all = shownTemplates
        let known = Set(TemplateScenario.ids)
        let extra = Set(all.map(\.scenario)).subtracting(known).sorted()
        return (TemplateScenario.ids + extra)
            .map { id in (TemplateScenario.label(id), all.filter { $0.scenario == id }) }
            .filter { !$0.1.isEmpty }
    }

    /// The bot a template's message goes to: the open one on this computer, else its first chat.
    func templateBot() -> Bot? {
        currentBotId.flatMap { model.bots[$0] } ?? model.roster.first { !$0.isGroup } ?? model.roster.first
    }

    /// Starts a chat from `template`: its message goes after what's already typed, then its chat opens.
    func use(_ template: DesignTemplate) {
        guard let bot = templateBot() else {
            model.lastError = L10n.tr("Add a bot to start from a template.")
            return
        }
        let current = model.composerDraft(for: bot.id)
        let kept = Self.withoutTrailingWhitespace(current)
        model.setComposerDraft(kept.isEmpty ? template.prompt : kept + "\n\n" + template.prompt, for: bot.id)
        viewingTemplate = nil
        onUseTemplate?(bot.id)
    }

    /// The text without the whitespace it ends with, so the template's line starts on its own.
    private static func withoutTrailingWhitespace(_ text: String) -> String {
        var end = text.endIndex
        while end > text.startIndex, text[text.index(before: end)].isWhitespace {
            end = text.index(before: end)
        }
        return String(text[..<end])
    }
}
