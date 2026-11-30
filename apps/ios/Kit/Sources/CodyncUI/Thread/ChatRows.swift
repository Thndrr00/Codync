import CodyncKit
import SwiftUI
import UIKit

/// The rows a conversation is made of.

/// OpenBot 010: branch only from the newest final answer, and never while the bot is still working.
public func branchAllowed(entry: Entry, last: Entry?, status: String) -> Bool {
    entry.kind == "agent" && entry.data.final == true && last?.id == entry.id && status != "working"
}

/// One chat-visible entry in a chat, with what can be done to it.
struct ChatRow: View {
    let entry: Entry
    let groupStart: Bool
    /// The bot or group the chat belongs to.
    let chat: Bot?
    let openTrace: () -> Void
    /// Quotes this message in the composer; nil where it can't be.
    var reply: (() -> Void)?
    /// Starts a thread branched from this message; nil in a thread.
    var branch: (() -> Void)?
    /// Opens this message's thread, from its chip; nil where there's nothing to open.
    var openThread: (() -> Void)?
    /// A failure notice's "Add a fallback": the bot's details.
    var addFallback: (() -> Void)?
    /// An artifact card's artifact, full size.
    var openArtifact: ((ArtifactRef) -> Void)?
    /// A voice call's line: the call's conversation.
    var openCall: (() -> Void)?
    @Environment(BotStore.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    /// The branch menu follows the last finished turn, not every replyable message (OpenBot 010).
    private var canBranch: Bool {
        let last = entry.threadId == nil ? model.entries[entry.botId]?.last { $0.threadId == nil }
                                        : model.threadEntries[entry.threadId ?? ""]?.last
        return branchAllowed(entry: entry, last: last, status: model.bots[entry.botId]?.status ?? "")
    }

    var body: some View {
        switch entry.kind {
        case "user":
            VStack(alignment: .trailing, spacing: 4) {
                if let person = entry.data.person, person.key != model.myKey, groupStart { PersonLabel(person: person) }
                UserBubble(entry: entry, chat: chat, reply: reply, branch: canBranch ? branch : nil)
                ReactionsRow(entry: entry)
                if let summary = entry.data.thread, let openThread {
                    ThreadChip(summary: summary, open: openThread)
                }
            }
            .animation(Motion.reduced(Motion.layout, reduceMotion), value: entry.data.reactions)
            .animation(Motion.reduced(Motion.layout, reduceMotion), value: entry.data.botReactions)
            .padding(.top, groupStart ? 12 : 4)
        case "agent":
            VStack(alignment: .leading, spacing: 4) {
                if chat?.isGroup == true, groupStart { AuthorLabel(botId: entry.data.author) }
                AgentBubble(entry: entry, openTrace: openTrace, reply: reply, openArtifact: openArtifact, branch: canBranch ? branch : nil)
                ReactionsRow(entry: entry)
                    .padding(.leading, chat?.isGroup == true ? 34 : 0)
                if let summary = entry.data.thread, let openThread {
                    ThreadChip(summary: summary, open: openThread)
                        .padding(.leading, chat?.isGroup == true ? 34 : 0)
                }
            }
            .animation(Motion.reduced(Motion.layout, reduceMotion), value: entry.data.reactions)
            .animation(Motion.reduced(Motion.layout, reduceMotion), value: entry.data.botReactions)
            .padding(.top, groupStart ? 12 : 4)
        case "permission":
            VStack(alignment: .leading, spacing: 4) {
                if chat?.isGroup == true { AuthorLabel(botId: entry.data.author) }
                PermissionCard(entry: entry, hostName: model.hostName, answering: model.answering[entry.id]) { option in
                    model.respond(entry, option: option)
                }
            }
            .padding(.top, 12)
        default:
            if let request = entry.data.connectionRequest {
                ConnectionRequestCard(entry: entry, request: request).padding(.top, 12)
            } else if let card = entry.data.handoff {
                HandoffCardRow(entry: entry, card: card).padding(.top, 10)
            } else if let change = entry.data.agentSwitch {
                AgentSwitchRow(entry: entry, change: change).padding(.top, 10)
            } else if entry.data.call != nil, let openCall {
                CallLineRow(entry: entry, open: openCall).padding(.top, 6)
            } else {
                NoticeRow(entry: entry, addFallback: addFallback).padding(.top, 10)
            }
        }
    }
}

/// A chat's time separator: Today 3:27 AM.
struct TimeSeparator: View {
    let date: Date

    var body: some View {
        Text(RelativeTime.separator(date))
            .font(.footnote)
            .foregroundStyle(Palette.tertiary)
            .frame(maxWidth: .infinity)
            .padding(.top, 18)
            .padding(.bottom, 6)
    }
}

/// Who wrote a message from another of your devices: their initials and name in their colour.
private struct PersonLabel: View {
    let person: Person

    var body: some View {
        HStack(spacing: 5) {
            Text(person.initials)
                .font(.system(size: 8, weight: .bold))
                .foregroundStyle(Palette.onAccent)
                .frame(width: 16, height: 16)
                .background(AvatarPalette.color(person.color), in: .circle)
            Text(person.name)
                .font(.caption.weight(.medium))
                .foregroundStyle(AvatarPalette.color(person.color))
        }
    }
}

/// Who wrote a message in a group: their avatar and name in their color.
struct AuthorLabel: View {
    let botId: String?
    /// The name for an author that isn't one of this computer's bots (a bot on another computer).
    var name: String?
    @Environment(BotStore.self) private var model

    var body: some View {
        let bot = botId.flatMap { model.bots[$0] }
        HStack(spacing: 8) {
            if let bot { CharacterAvatar(bot: bot, size: 26, animated: false) }
            Text(model.authorName(botId, fallback: name))
                .font(.subheadline.weight(.medium))
                .foregroundStyle(bot.map { AvatarPalette.color($0.avatarColor) } ?? Palette.secondary)
        }
    }
}

/// Pin or Unpin on a message: a pin stays at hand in the chat's pin list.
private func pinItem(_ entry: Entry, _ model: BotStore) -> MenuItem {
    entry.data.pinned == nil
        ? MenuItem("Pin", icon: "pin") { model.setPinned(entry) }
        : MenuItem("Unpin", icon: "pin.slash") { model.setPinned(entry) }
}

/// The message a reply quotes, as its first line without Markdown markers. Tapping it opens the
/// quoted message in its context (OpenBot 0.70.0's message jump).
struct QuoteLine: View {
    let text: String
    /// Its ink: the bubble's own on a Solid fill, the theme's secondary otherwise.
    var color: Color = Palette.secondary
    /// Opens the quoted message; nil where no jump is offered.
    var open: (() -> Void)?

    var body: some View {
        let quote = Label {
            Text(L10n.tr("“\(MessagePreview.text(text))”")).lineLimit(1)
        } icon: {
            Image(systemName: "text.bubble")
        }
        .font(.subheadline)
        .foregroundStyle(color)
        Group {
            if let open {
                Button(action: open) { quote }
                    .buttonStyle(.plain)
            } else {
                quote
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Replying to \(text)")
        .accessibilityAddTraits(open == nil ? AccessibilityTraits() : .isButton)
        .accessibilityHint(open == nil ? "" : L10n.tr("Opens the quoted message"))
    }
}

struct UserBubble: View {
    let entry: Entry
    /// The bot or group this chat belongs to: its avatar colour fills the person's bubbles.
    let chat: Bot?
    var reply: (() -> Void)?
    /// Starts a thread branched from this message; nil in a thread.
    var branch: (() -> Void)?
    @Environment(BotStore.self) private var model
    @AppStorage(YourBubbleStyle.storageKey) private var yourBubbles = YourBubbleStyle.solid
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    /// The quote this message answers, opened in the host's message context.
    @State private var context: MessageContextRequest?

    /// Settings › Appearance › Your bubbles for this chat; nil keeps the Classic look.
    private var look: YourBubbleLook? { yourBubbles.look(for: chat, dark: colorScheme == .dark) }

    var body: some View {
        VStack(alignment: .trailing, spacing: 4) {
            if let attachments = entry.data.attachments, !attachments.isEmpty {
                AttachmentList(attachments: attachments, botId: entry.botId)
            }
            if !(entry.data.text ?? "").isEmpty || entry.data.replyTo != nil { text }
                status
        }
        .frame(maxWidth: .infinity, alignment: .trailing)
        .padding(.leading, 56)
        .animation(Motion.reduced(Motion.morph, reduceMotion), value: yourBubbles)
        .codyncSheet(item: $context) { MessageContextView(request: $0) }
    }

    private var text: some View {
            VStack(alignment: .leading, spacing: 4) {
                if let quote = entry.data.replyTo {
                    QuoteLine(text: quote.text, color: look?.secondaryInk ?? Palette.secondary) {
                        context = MessageContextRequest(botId: entry.botId, entryId: quote.id, threadId: entry.threadId)
                    }
                }
                if let text = entry.data.text, !text.isEmpty {
                    Text(text)
                        .font(.body)
                        .foregroundStyle(look?.ink ?? Palette.text)
                        .textSelection(.enabled)
                        .paragraphDirection(of: text)
                }
            }
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
                .background(look?.fill ?? Palette.bubbleUser, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                .contextActions(reactions: model.reactionPick(entry)) {
                    var items = [MenuItem("Copy", icon: "square.on.square") { Pasteboard.copy(entry.data.text) }]
                    if let reply { items.append(MenuItem("Reply", icon: "arrowshape.turn.up.left", action: reply)) }
                    if let branch { items.append(MenuItem("Branch from here", icon: "arrow.triangle.branch", action: branch)) }
                    items.append(pinItem(entry, model))
                    return items
                }
                .swipeToReply(reply)
    }

    /// This message's chat or thread, as this device holds it, for whether an earlier one did not go.
    private var lane: [Entry] {
        entry.threadId.flatMap { model.threadEntries[$0] } ?? model.entries[entry.botId] ?? []
    }

    @ViewBuilder private var status: some View {
        switch entry.data.status {
        case "sending":
            Text(L10n.tr("Sending…")).font(.caption2).foregroundStyle(Palette.tertiary)
        case "failed":
            HStack(spacing: 10) {
                Label(L10n.tr("Failed to send"), systemImage: "exclamationmark.circle.fill").foregroundStyle(Palette.danger)
                Button(L10n.tr("Resend"), systemImage: "arrow.clockwise") { model.retry(entry) }
                    .labelStyle(.iconOnly).help("Resend").accessibilityLabel(L10n.tr("Resend"))
                Button(L10n.tr("Delete"), systemImage: "trash") { model.discard(entry) }
                    .labelStyle(.iconOnly).help("Delete").accessibilityLabel(L10n.tr("Delete"))
            }
            .buttonStyle(.plain)
            .font(.caption2.bold())
        case "cancelled":
            Text(L10n.tr("Not sent — stopped")).font(.caption2).foregroundStyle(Palette.tertiary)
        case "waiting", "held":
            HStack(spacing: 10) {
                Text(L10n.tr(heldByUnsent(entry, in: lane)
                             ? "Waits for the message that was not sent"
                             : "Waiting for the computer to come online"))
                    .foregroundStyle(Palette.tertiary)
                Button(L10n.tr("Cancel"), systemImage: "xmark.circle") { model.cancelQueued(entry) }
                    .labelStyle(.iconOnly)
                    .help("Don't send")
                    .accessibilityLabel("Don't send")
            }
            .buttonStyle(.plain)
            .font(.caption2)
        case "delivering":
            Label(L10n.tr("Delivered to the computer"), systemImage: "checkmark.circle")
                .font(.caption2).foregroundStyle(Palette.tertiary)
                .accessibilityLabel(L10n.tr("Delivered"))
        // The state the host already sends for a message that got through; no extra polling.
        case "sent", "delivered":
            Image(systemName: "checkmark.circle.fill")
                .font(.caption2)
                .foregroundStyle(Palette.accent)
                .accessibilityLabel(L10n.tr("Delivered"))
        default:
                EmptyView()
        }
    }
}

struct AgentBubble: View {
    let entry: Entry
    let openTrace: () -> Void
    var reply: (() -> Void)?
    var openArtifact: ((ArtifactRef) -> Void)?
    /// Starts a thread branched from this message; nil in a thread.
    var branch: (() -> Void)?
    @Environment(BotStore.self) private var model

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Group {
                if let artifact = entry.data.artifact {
                    ArtifactCard(botId: entry.botId, ref: artifact) { openArtifact?(artifact) }
                } else if let files = entry.data.files, !files.isEmpty {
                    ForEach(files) { file in FileDownloadCard(entry: entry, file: file) }
                    // A file a media tool made keeps what was asked for under it.
                    if entry.data.media != nil, let asked = entry.data.text, !asked.isEmpty {
                        MarkdownText(asked).equatable()
                            .padding(.horizontal, 16)
                            .padding(.vertical, 10)
                            .background(Palette.bubbleAgent, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                    }
                } else {
                    MarkdownText(entry.data.text ?? "").equatable()
                        .padding(.horizontal, 16)
                        .padding(.vertical, 10)
                        .background(Palette.bubbleAgent, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
                        .swipeToReply(reply)
                }
            }
                .contextActions(reactions: model.reactionPick(entry)) {
                    var items = [
                        MenuItem("Copy", icon: "square.on.square") { Pasteboard.copy(entry.data.text) },
                        MenuItem("Show what it did", icon: "list.bullet", action: openTrace),
                    ]
                    if let reply { items.insert(MenuItem("Reply", icon: "arrowshape.turn.up.left", action: reply), at: 1) }
                    if let branch { items.insert(MenuItem("Branch from here", icon: "arrow.triangle.branch", action: branch), at: items.count) }
                    items.insert(pinItem(entry, model), at: items.count - 1)
                    return items
                }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.trailing, 40)
    }
}


struct NoticeRow: View {
    let entry: Entry
    var addFallback: (() -> Void)?

    var body: some View {
        let text = entry.data.text ?? ""
        // A call an older app logged, with no conversation to open.
        if let seconds = entry.data.callSeconds {
            Label(L10n.tr(text) + callLength(seconds), systemImage: "waveform")
                .font(.footnote.monospacedDigit())
                .foregroundStyle(Palette.secondary)
                .frame(maxWidth: .infinity)
        } else {
            styled(text)
        }
    }

    @ViewBuilder private func styled(_ text: String) -> some View {
        switch entry.data.style {
        case "error":
            VStack(alignment: .leading, spacing: 10) {
                Label {
                    Text(L10n.tr(text)).font(.footnote).foregroundStyle(Palette.text).textSelection(.enabled)
                } icon: {
                    Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(Palette.danger)
                }
                // Ported from OpenBot 0.70.0: the reason and its context go to the clipboard for a report.
                Button(L10n.tr("Copy"), action: copyDetails(text)).buttonStyle(.secondary)
                if entry.data.addFallback == true, let addFallback {
                    Button(L10n.tr("Add a fallback"), action: addFallback).buttonStyle(.secondary)
                }
            }
            .padding(12)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Palette.danger.opacity(0.12), in: RoundedRectangle(cornerRadius: 12))
        default:
            Text(L10n.tr(text))
                .font(.footnote)
                .foregroundStyle(Palette.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: .infinity)
        }
    }

    private func copyDetails(_ text: String) -> () -> Void {
        {
            let at = Date(timeIntervalSince1970: TimeInterval(entry.createdAt) / 1000)
            let stamp = at.formatted(date: .abbreviated, time: .shortened)
            UIPasteboard.general.string = L10n.tr(text) + "\n\n— " + (entry.data.author ?? entry.botId) + " · " + stamp
        }
    }
}

/// The bot's current activity and elapsed time; with thinking details on (Settings), a tap unfolds the turn's steps.
struct WorkingIndicator: View {
    let bot: Bot
    let steps: [Entry]
    @AppStorage(ThinkingDetails.storageKey) private var details = false
    @State private var expanded = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var open: Bool { details && expanded }

    var body: some View {
        let shape = RoundedRectangle(cornerRadius: 18, style: .continuous)
        VStack(alignment: .leading, spacing: 0) {
            if details {
                Button {
                    withAnimation(Motion.reduced(Motion.layout, reduceMotion)) { expanded.toggle() }
                } label: {
                    status.contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityHint(L10n.tr(open ? "Hide steps" : "Show steps"))
                .accessibilityValue(open ? "Expanded" : "Collapsed")
            } else {
                status
            }
            if open {
                WorkingSteps(steps: steps)
                    .padding(.top, 12)
                    .transition(.opacity)
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .frame(maxWidth: open ? .infinity : nil, alignment: .leading)
        .background(Palette.bubbleAgent, in: shape)
        // Folding steps never cross the pill's edge.
        .clipShape(shape)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.trailing, 40)
    }

    private var status: some View {
        HStack(spacing: 8) {
            ThinkingOrb(state: bot.needsInput ? .listening : .working, size: 16, color: bot.needsInput ? Palette.warning : Palette.secondary)
            Text(L10n.tr(bot.activity.isEmpty ? "Working…" : bot.activity))
                .font(.subheadline)
                .foregroundStyle(bot.needsInput ? Palette.warning : Palette.secondary)
                .lineLimit(1)
                .frame(maxWidth: open ? .infinity : nil, alignment: .leading)
            if let started = bot.startedAt {
                Text(Date(milliseconds: started), style: .timer)
                    .font(.footnote.monospacedDigit())
                    .foregroundStyle(Palette.tertiary)
            }
            if details {
                Image(systemName: "chevron.right")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(Palette.tertiary)
                    .rotationEffect(.degrees(open ? 90 : 0))
            }
        }
    }
}

/// The turn's thinking, narration, tool calls and plan: hugs them, scrolls once they're taller than
/// 280 points, and keeps the newest in view. One scroll view, so what the reader unfolds stays unfolded.
/// A turn can have none yet: Claude's thinking text arrives as its thinking ends.
private struct WorkingSteps: View {
    let steps: [Entry]

    var body: some View {
        CappedHeight(max: 280) {
            ScrollView {
                VStack(alignment: .leading, spacing: 10) {
                    if steps.isEmpty { Text(L10n.tr("Nothing yet.")).foregroundStyle(Palette.tertiary) }
                    ForEach(steps) { TraceRow(entry: $0, unfolded: true) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .scrollIndicators(.hidden)
            .scrollBounceBehavior(.basedOnSize)
            .defaultScrollAnchor(.bottom)
        }
    }
}

extension BotStore {
    /// The quick-reaction row for a message.
    func reactionPick(_ entry: Entry) -> ReactionPick {
        ReactionPick(emoji: Self.quickReactions, chosen: entry.data.reactions ?? []) { self.react(entry, $0) }
    }
}

/// A message's thread, under it: who replied, how many, and how recently (or how many are new). Slack's chip.
struct ThreadChip: View {
    let summary: ThreadSummary
    let open: () -> Void
    @Environment(BotStore.self) private var model

    var body: some View {
        if summary.count > 0 {
            Button(action: open) {
                HStack(spacing: 6) {
                    let authors = (summary.authors ?? []).compactMap { model.bots[$0] }
                    if !authors.isEmpty {
                        HStack(spacing: -6) {
                            ForEach(authors.prefix(3)) { bot in CharacterAvatar(bot: bot, size: 18, animated: false) }
                        }
                    }
                    Text(summary.count == 1 ? "1 reply" : "\(summary.count) replies")
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(Palette.accent)
                    if summary.unread > 0 {
                        Text("\(summary.unread) new")
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(Palette.text)
                    } else if let at = summary.lastAt, at > 0 {
                        Text(RelativeTime.day(Date(milliseconds: at)))
                            .font(.footnote)
                            .foregroundStyle(Palette.tertiary)
                    }
                    Image(systemName: "chevron.right")
                        .font(.system(size: 10, weight: .semibold))
                        .foregroundStyle(Palette.tertiary)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(Palette.surface, in: Capsule())
                .contentShape(Capsule())
            }
            .buttonStyle(PressScale())
            .accessibilityLabel(
                "View thread, \(summary.count) \(summary.count == 1 ? "reply" : "replies")"
                    + (summary.unread > 0 ? ", \(summary.unread) new" : "")
            )
        }
    }
}

/// A message's reactions: the user's (tapping one takes it back), then the bots', each emoji with
/// the avatars of the bots that chose it.
struct ReactionsRow: View {
    let entry: Entry
    @Environment(BotStore.self) private var model

    var body: some View {
        let mine = entry.data.reactions ?? []
        let theirs = entry.data.botReactionGroups
            .map { (emoji: $0.emoji, bots: $0.bots.compactMap { model.bots[$0] }) }
            .filter { !$0.bots.isEmpty }
        if !mine.isEmpty || !theirs.isEmpty {
            HStack(spacing: 4) {
                ForEach(mine, id: \.self) { emoji in
                    Button { model.react(entry, emoji) } label: {
                        Text(emoji)
                            .font(.system(size: 15))
                            .padding(.horizontal, 8)
                            .padding(.vertical, 3)
                            .background(Palette.surface, in: Capsule())
                            .contentShape(Capsule())
                    }
                    .buttonStyle(PressScale())
                    .help("Remove \(emoji)")
                    .accessibilityLabel("Remove reaction \(emoji)")
                    .transition(.scale.combined(with: .opacity))
                }
                ForEach(theirs, id: \.emoji) { group in
                    HStack(spacing: 4) {
                        Text(group.emoji).font(.system(size: 15))
                        HStack(spacing: -5) {
                            ForEach(group.bots.prefix(3)) { bot in CharacterAvatar(bot: bot, size: 16, animated: false) }
                        }
                    }
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background(Palette.surface, in: Capsule())
                    .accessibilityElement(children: .ignore)
                    .accessibilityLabel("\(group.bots.map(\.name).joined(separator: ", ")) reacted \(group.emoji)")
                    .transition(.scale.combined(with: .opacity))
                }
            }
        }
    }
}

/// iPhone: a row renders again only when what it shows changed, so a reply being written
/// elsewhere in the chat skips it.
extension ChatRow: @MainActor Equatable {
    static func == (a: Self, b: Self) -> Bool {
        a.entry == b.entry && a.groupStart == b.groupStart && a.chat?.isGroup == b.chat?.isGroup
            && a.chat?.isWorking == b.chat?.isWorking && (a.reply == nil) == (b.reply == nil)
    }
}
