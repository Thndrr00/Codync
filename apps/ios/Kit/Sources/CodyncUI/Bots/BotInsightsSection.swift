import CodyncKit
import SwiftUI

/// The bot's routines, model and daily use, read from the host's `botInsights` method.
struct BotInsightsSection: View {
    let botId: String
    @Environment(BotStore.self) private var model
    @State private var insights: BotInsights?
    @State private var failed = false

    var body: some View {
        CardSection(L10n.tr("Insights")) {
            if failed {
                Text(L10n.tr("Could not load insights.")).font(.footnote).foregroundStyle(Palette.secondary)
            } else if let insights {
                VStack(alignment: .leading, spacing: 10) {
                    if !insights.description.isEmpty {
                        Text(insights.description).font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    if let provider = insights.provider {
                        Label {
                            Text(provider).font(.subheadline).foregroundStyle(Palette.text)
                        } icon: {
                            Image(systemName: "cpu").foregroundStyle(Palette.secondary)
                        }
                    }
                    HStack(spacing: 12) {
                        Text("\(L10n.tr("Tokens")): \(insights.usage.usedText)")
                        Text("\(L10n.tr("Skills")): \(insights.skills.total)")
                    }
                    .font(.footnote)
                    .foregroundStyle(Palette.secondary)
                    let inputsteps = insights.inputsteps
                    Text(inputsteps.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Steps")): \(inputsteps.steps)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Clicks")): \(inputsteps.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mcpremote = insights.mcpremote
                    Text(mcpremote.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Servers")): \(mcpremote.servers)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Tools")): \(mcpremote.tools)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let composio = insights.composio
                    Text(composio.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Signed in")): \(composio.signedIn ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Answer")): \(composio.failed ? L10n.tr("Error") : composio.text)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let computerrules = insights.computerrules
                    Text(computerrules.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Window actions")): \(computerrules.actions)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Last step")): \(computerrules.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let storage = insights.storage
                    Text(storage.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Freed")): \(storage.freed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Cleaned")): \(storage.cleaned)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let groups = insights.groups
                    Text(groups.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Members")): \(groups.members)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Lead")): \(groups.lead)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let focusedwindow = insights.focusedwindow
                    Text(focusedwindow.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("App")): \(focusedwindow.app.isEmpty ? "-" : focusedwindow.app)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Title")): \(focusedwindow.title.isEmpty ? "-" : focusedwindow.title)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentupdates = insights.agentupdates
                    Text(agentupdates.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Latest")): \(agentupdates.latest)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Updates with")): \(agentupdates.via)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let directapps = insights.directapps
                    Text(directapps.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Apps")): \(directapps.apps)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("No sign-in")): \(directapps.open)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pairgrants = insights.pairgrants
                    Text(pairgrants.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kept")): \(pairgrants.kept) / \(pairgrants.cap)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Left")): \(pairgrants.left)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let outsideapi = insights.outsideapi
                    Text(outsideapi.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Keys")): \(outsideapi.keys)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("MCP")): \(outsideapi.mcp ? L10n.tr("On") : L10n.tr("Off"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let linkedcomputer = insights.linkedcomputer
                    Text(linkedcomputer.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Linked")): \(linkedcomputer.linked ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Computer")): \(linkedcomputer.name.isEmpty ? "-" : linkedcomputer.name)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let screencontrol = insights.screencontrol
                    Text(screencontrol.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Held")): \(screencontrol.held ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mine")): \(screencontrol.mine ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let windowrows = insights.windowrows
                    Text(windowrows.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(windowrows.rows)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Changes")): \(windowrows.changes)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let memoryembed = insights.memoryembed
                    Text(memoryembed.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Dimensions")): \(memoryembed.dims)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Alike")): \(memoryembed.similarity)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let modelcatalog = insights.modelcatalog
                    Text(modelcatalog.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Models")): \(modelcatalog.models)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Read")): \(modelcatalog.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let globaldefaults = insights.globaldefaults
                    Text(globaldefaults.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(globaldefaults.line).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Own now")): \(globaldefaults.dropped)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dictationflow = insights.dictationflow
                    Text(dictationflow.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Words")): \(dictationflow.words)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rate")): \(dictationflow.rate) wpm").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicefollow = insights.voicefollow
                    Text(voicefollow.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Last")): \(voicefollow.last.isEmpty ? "-" : voicefollow.last)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Undo")): \(voicefollow.reversible ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let releasepick = insights.releasepick
                    Text(releasepick.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Running")): \(releasepick.current)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Newest")): \(releasepick.version)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let focusclock = insights.focusclock
                    Text(focusclock.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Phase")): \(focusclock.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Left")): \(focusclock.clock)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dictationkeys = insights.dictationkeys
                    Text(dictationkeys.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Phase")): \(dictationkeys.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Shortcut")): \(dictationkeys.problem)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pillsessions = insights.pillsessions
                    Text(pillsessions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Live")): \(pillsessions.live)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Working")): \(pillsessions.working)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dictationstats = insights.dictationstats
                    Text(dictationstats.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Period")): \(dictationstats.label)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Saved")): \(dictationstats.saved)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dictationlanes = insights.dictationlanes
                    Text(dictationlanes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Best")): \(dictationlanes.best ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Listening")): \(dictationlanes.lanes)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let echofilter = insights.echofilter
                    Text(echofilter.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kept")): \(echofilter.kept)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("From speakers")): \(echofilter.removed)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mailtriage = insights.mailtriage
                    Text(mailtriage.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Action")): \(mailtriage.action ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Reason")): \(mailtriage.reason ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let islandplacement = insights.islandplacement
                    Text(islandplacement.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Placement")): \(islandplacement.placement)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pills")): \(islandplacement.pills)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let focusdisplay = insights.focusdisplay
                    Text(focusdisplay.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pill")): \(focusdisplay.pill)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Elapsed")): \(focusdisplay.percent)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicepick = insights.voicepick
                    Text(voicepick.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Voice")): \(voicepick.voice ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Installed")): \(voicepick.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let linkadmission = insights.linkadmission
                    Text(linkadmission.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Known")): \(linkadmission.known)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pressure")): \(linkadmission.pressure)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let linkprotocol = insights.linkprotocol
                    Text(linkprotocol.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Computer")): \(linkprotocol.instance)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Port")): \(linkprotocol.port)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sessionboard = insights.sessionboard
                    Text(sessionboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sessions")): \(sessionboard.sessions)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(sessionboard.waiting)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let turnend = insights.turnend
                    Text(turnend.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Silence")): \(turnend.label)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Open")): \(turnend.extending ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let wakephrase = insights.wakephrase
                    Text(wakephrase.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Command")): \(wakephrase.command.isEmpty ? "-" : wakephrase.command)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Heard")): \(wakephrase.repeats)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let energyvad = insights.energyvad
                    Text(energyvad.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(energyvad.active ? L10n.tr("Listening") : L10n.tr("Quiet"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Level")): \(energyvad.power)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let transcriptlog = insights.transcriptlog
                    Text(transcriptlog.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Newest")): \(transcriptlog.newest ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Went to")): \(transcriptlog.label ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let entityresolve = insights.entityresolve
                    Text(entityresolve.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Said")): \(entityresolve.query)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Matched")): \(entityresolve.id ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voiceintents = insights.voiceintents
                    Text(voiceintents.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kind")): \(voiceintents.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Undo")): \(voiceintents.inverse ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let captionbox = insights.captionbox
                    Text(captionbox.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Heard")): \(captionbox.heard.isEmpty ? "-" : captionbox.heard)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("More")): \(captionbox.more ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let questionqueue = insights.questionqueue
                    Text(questionqueue.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Question")): \(questionqueue.head ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(questionqueue.count) / \(questionqueue.max)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let approvalqueue = insights.approvalqueue
                    Text(approvalqueue.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Request")): \(approvalqueue.head ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(approvalqueue.count) / \(approvalqueue.max)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let shortcutspecs = insights.shortcutspecs
                    Text(shortcutspecs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Open chat")): \(shortcutspecs.display ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Enabled")): \(shortcutspecs.enabled) / \(shortcutspecs.actionCount)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let workstreak = insights.workstreak
                    Text(workstreak.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Mood")): \(workstreak.mood)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Review")): \(workstreak.moments) / \(workstreak.needed)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let claudehost = insights.claudehost
                    Text(claudehost.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("App")): \(claudehost.name)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pill")): \(claudehost.pill)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let launchscript = insights.launchscript
                    Text(launchscript.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Terminal")): \(launchscript.terminal)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Way")): \(launchscript.way)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let settingsfile = insights.settingsfile
                    Text(settingsfile.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("File")): \(settingsfile.file)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Hooks")): \(settingsfile.hooks)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let contributions = insights.contributions
                    Text(contributions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Active days")): \(contributions.active) / \(contributions.days)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Longest run")): \(contributions.longestRun) d").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pulseevents = insights.pulseevents
                    Text(pulseevents.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("My PRs")): \(pulseevents.mine)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Events")): \(pulseevents.events.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let phoneinstructions = insights.phoneinstructions
                    Text(phoneinstructions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Claude")): \(phoneinstructions.executable ?? L10n.tr("not found"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Expires")): \(phoneinstructions.maxAge) min").font(.footnote).foregroundStyle(Palette.tertiary)
                    let notebuilder = insights.notebuilder
                    Text(notebuilder.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Lines")): \(notebuilder.lines)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mine")): \(notebuilder.mine) · \(L10n.tr("Others")): \(notebuilder.others)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let stripebalance = insights.stripebalance
                    Text(stripebalance.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Balance")): \(stripebalance.primary ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Charges")): \(stripebalance.charges)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let nowplayingbar = insights.nowplayingbar
                    Text(nowplayingbar.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Elapsed")): \(nowplayingbar.elapsed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Volume")): \(nowplayingbar.volume)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let clipboardpaste = insights.clipboardpaste
                    Text(clipboardpaste.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Session")): \(clipboardpaste.target ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Outcome")): \(clipboardpaste.outcome)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let inboxsweep = insights.inboxsweep
                    Text(inboxsweep.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Removing")): \(inboxsweep.removing)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Keeps")): \(inboxsweep.keepDays) days").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cryptoquotes = insights.cryptoquotes
                    Text(cryptoquotes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    ForEach(cryptoquotes.rows.prefix(2), id: \.symbol) { row in
                        Text("\(row.symbol): \(row.price) · \(row.change)").font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    Text("\(L10n.tr("Up")): \(cryptoquotes.up) / \(cryptoquotes.coins)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let portfolio = insights.portfolio
                    Text(portfolio.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Total")): \(portfolio.total)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Holdings")): \(portfolio.holdings) · \(portfolio.exchanges)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let spotlightindex = insights.spotlightindex
                    Text(spotlightindex.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Records")): \(spotlightindex.records)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Expired")): \(spotlightindex.expired)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let turnarchive = insights.turnarchive
                    Text(turnarchive.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Today")): \(turnarchive.turns)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Lines")): \(turnarchive.lines)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentbackdrop = insights.agentbackdrop
                    Text(agentbackdrop.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Glow")): \(agentbackdrop.glow)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Points")): \(agentbackdrop.points.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let servicedetail = insights.servicedetail
                    Text(servicedetail.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tone")): \(servicedetail.label)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Sections")): \(servicedetail.sections)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let servicesnapshot = insights.servicesnapshot
                    Text(servicesnapshot.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    ForEach(servicesnapshot.rows.prefix(2), id: \.pill) { row in
                        Text(row.line).font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    Text("\(L10n.tr("Warnings")): \(servicesnapshot.warnings)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let phonenotify = insights.phonenotify
                    Text(phonenotify.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Quiet")): \(phonenotify.quiet ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Announced")): \(phonenotify.announced)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveactivity = insights.liveactivity
                    Text(liveactivity.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Shows")): \(liveactivity.compact)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Others")): \(liveactivity.others)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let notesummary = insights.notesummary
                    Text(notesummary.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Engine")): \(notesummary.label)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Parts")): \(notesummary.parts)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let notecorrect = insights.notecorrect
                    Text(notecorrect.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Fixed")): \(notecorrect.fixed) / \(notecorrect.lines)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Names")): \(notecorrect.names)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let flowhistory = insights.flowhistory
                    Text(flowhistory.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Today")): \(flowhistory.today) · \(flowhistory.todayTitle)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Days")): \(flowhistory.days)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cleanup = insights.cleanup
                    Text(cleanup.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Believed")): \(cleanup.believed ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Model")): \(cleanup.model)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let insightbars = insights.insightbars
                    Text(insightbars.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Days")): \(insightbars.days) · \(L10n.tr("Quiet days")) \(insightbars.quiet)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Apps")): \(insightbars.appsLine)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let flowsettings = insights.flowsettings
                    Text(flowsettings.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Engine")): \(flowsettings.engine) · \(L10n.tr("Style")) \(flowsettings.style)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("History")): \(flowsettings.history)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dictionary = insights.dictionary
                    Text(dictionary.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Words")): \(dictionary.words) · \(L10n.tr("Replacements")) \(dictionary.replacements)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Snippets")): \(dictionary.snippets)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mochitroupe = insights.mochitroupe
                    Text(mochitroupe.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(mochitroupe.line).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Speed")): \(mochitroupe.speed[0])–\(mochitroupe.speed[1])/s").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pillframe = insights.pillframe
                    Text(pillframe.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Size")): \(pillframe.width) × \(pillframe.height)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Bars")): \(pillframe.bars) · \(L10n.tr("Announcement")) \(pillframe.announcement ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let modeldownload = insights.modeldownload
                    Text(modeldownload.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(modeldownload.state) · \(L10n.tr("Action")) \(modeldownload.action)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Languages")): \(modeldownload.languages)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let flowlanguages = insights.flowlanguages
                    Text(flowlanguages.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Language")): \(flowlanguages.chosen)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Variants")): \(flowlanguages.variants) · \(flowlanguages.family ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicemail = insights.voicemail
                    Text(voicemail.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("To")): \(voicemail.recipient.isEmpty ? "—" : voicemail.recipient) · \(voicemail.subject ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("File")): \(voicemail.file ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicetopics = insights.voicetopics
                    Text(voicetopics.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Topic")): \(voicetopics.label)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Question")): \(voicetopics.question ? L10n.tr("Yes") : L10n.tr("No")) · \(L10n.tr("Service")) \(voicetopics.service ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voiceanswer = insights.voiceanswer
                    Text(voiceanswer.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(voiceanswer.line).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Service")): \(voiceanswer.service) · \(voiceanswer.french ? "fr" : "en")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicesettings = insights.voicesettings
                    Text(voicesettings.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Language")): \(voicesettings.language) · \(L10n.tr("Listens")) \(voicesettings.listen)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Engine")): \(voicesettings.engine) · \(L10n.tr("Microphone")) \(voicesettings.mic)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let turnsnapshot = insights.turnsnapshot
                    Text(turnsnapshot.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Files")): \(turnsnapshot.files) · +\(turnsnapshot.added) −\(turnsnapshot.removed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Failed")): \(turnsnapshot.failed)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voiceparse = insights.voiceparse
                    Text(voiceparse.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Cleaned")): \(voiceparse.line.isEmpty ? "—" : voiceparse.line)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Words")): \(voiceparse.words) · \(L10n.tr("Parts")) \(voiceparse.parts.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voiceweb = insights.voiceweb
                    Text(voiceweb.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Query")): \(voiceweb.query ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Question")): \(voiceweb.question ? L10n.tr("Yes") : L10n.tr("No")) · \(L10n.tr("App")) \(voiceweb.app ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let whatsappgateway = insights.whatsappgateway
                    Text(whatsappgateway.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Verified")): \(whatsappgateway.verified ? L10n.tr("Yes") : L10n.tr("No")) · \(whatsappgateway.media ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Chat")): \(whatsappgateway.chat ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let whatsapprest = insights.whatsapprest
                    Text(whatsapprest.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Device")): \(whatsapprest.device ?? "—") · \(L10n.tr("Link")) \(whatsapprest.link ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Version")): \(whatsapprest.version ?? "—") · \(whatsapprest.zip ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let hubpages = insights.hubpages
                    Text(hubpages.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Page")): \(hubpages.title.isEmpty ? "—" : hubpages.title) · \(hubpages.group.isEmpty ? "—" : hubpages.group)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pages")): \(hubpages.pages.count) · \(L10n.tr("Next")) \(hubpages.next.isEmpty ? "—" : hubpages.next)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let phoneactions = insights.phoneactions
                    Text(phoneactions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Decision")): \(phoneactions.decision) · \(L10n.tr("Unlock")) \(phoneactions.unlock ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pill")): \(phoneactions.pill.isEmpty ? "—" : phoneactions.pill) · \(phoneactions.reply ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatpull = insights.chatpull
                    Text(chatpull.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Reveal")): \(Int((chatpull.reveal * 100).rounded()))% · \(Int(chatpull.pull.rounded())) px").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Settle")): \(chatpull.settle) · \(Int(chatpull.ms.rounded())) ms").font(.footnote).foregroundStyle(Palette.tertiary)
                    let applinks = insights.applinks
                    Text(applinks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Opens")): \(applinks.href ?? applinks.web ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Sections")): \(applinks.sections) · \(applinks.chat)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let typescale = insights.typescale
                    Text(typescale.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(typescale.os) · \(typescale.style) · \(typescale.weight ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Variant")): \(typescale.variant) · \(typescale.variantSize.map { "\($0)" } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let picturezoom = insights.picturezoom
                    Text(picturezoom.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Double tap")): \(String(format: "%.2f", picturezoom.doubleTap))× · \(L10n.tr("Most")) \(String(format: "%.1f", picturezoom.max))×").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Closes")): \(picturezoom.closes ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let humancheck = insights.humancheck
                    Text(humancheck.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Event")): \(humancheck.event ?? "—") · \(L10n.tr("Stays")) \(humancheck.stays ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Broken")): \(humancheck.broken ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let messagereceipts = insights.messagereceipts
                    Text(messagereceipts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Status")): \(messagereceipts.status ?? "—") · \(messagereceipts.ticks)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Seen")): \(messagereceipts.seen.count) · \(messagereceipts.done ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatlook = insights.chatlook
                    Text(chatlook.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Style")): \(chatlook.style) · \(chatlook.chatTone)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Words")): \(Int(chatlook.words)) / \(Int(chatlook.lineHeight))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let wallpaper = insights.wallpaper
                    Text(wallpaper.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kind")): \(wallpaper.label) · \(wallpaper.color ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Own")): \(wallpaper.own ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let canvascamera = insights.canvascamera
                    Text(canvascamera.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Zoom")): \(String(format: "%.2f", canvascamera.zoom))× · \(L10n.tr("Dots")) \(Int(canvascamera.dots)) px").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Max")): \(canvascamera.maxZoom)×").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sheetcamera = insights.sheetcamera
                    Text(sheetcamera.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(sheetcamera.rows) · \(L10n.tr("Cols")) \(sheetcamera.cols)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Visible")): \(sheetcamera.visible.r1)–\(sheetcamera.visible.r2)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let serverplaces = insights.serverplaces
                    Text(serverplaces.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Places")): \(serverplaces.signedIn.count) · \(L10n.tr("Host")) \(serverplaces.host)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Prefix")): \(serverplaces.prefix.isEmpty ? "—" : serverplaces.prefix)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let conversations = insights.conversations
                    Text(conversations.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Unread")): \(conversations.unread) · \(L10n.tr("Threads")) \(conversations.threads) · \(L10n.tr("Waiting")) \(conversations.waiting)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("On top")): \(conversations.favoritesFirst ?? "—") · \(L10n.tr("Mission")): \(conversations.mission ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let skyfield = insights.skyfield
                    Text(skyfield.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tone")): \(skyfield.webTone) · \(L10n.tr("Sky")) \(String(format: "%.2f", skyfield.sky))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Sprites")): \(skyfield.sprites) · \(L10n.tr("Grid")) \(Int(skyfield.grid.w)) × \(Int(skyfield.grid.h))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let canvasboard = insights.canvasboard
                    Text(canvasboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Points")): \(canvasboard.stroke.points.count / 2) · \(L10n.tr("Pen")) \(canvasboard.pen.color) \(String(format: "%.0f", canvasboard.pen.width))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pending")): \(canvasboard.pending)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let livetalk = insights.livetalk
                    Text(livetalk.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pins")): \(livetalk.pins) · \(L10n.tr("Open")) \(livetalk.open) · \(L10n.tr("Agent")) \(livetalk.agent ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Draft")): \(livetalk.draft.map { "#\($0.n)" } ?? "—") · \(L10n.tr("Quote")) \(livetalk.quote.label)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let fileview = insights.fileview
                    Text(fileview.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Type")): \(fileview.picture.type) \(fileview.picture.ext) · \(L10n.tr("Video")) \(fileview.clock)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Tile")): \(fileview.tile.width) px · \(fileview.pdf.previewable ? L10n.tr("Preview") : "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let slidedeck = insights.slidedeck
                    Text(slidedeck.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Scale")): \(String(format: "%.2f", slidedeck.scale)) · \(L10n.tr("Slide")) \(Int(slidedeck.height)) pt").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Paragraphs")): \(slidedeck.paragraphs.count) · \(L10n.tr("Starts")) #\(slidedeck.start + 1)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let calendarpager = insights.calendarpager
                    Text(calendarpager.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Today")): \(calendarpager.today) · \(L10n.tr("Week")) \(calendarpager.weekStart)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Month")): \(calendarpager.monthStart) → \(calendarpager.nextMonth) · \(calendarpager.weeks.count) \(L10n.tr("weeks"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let connectorgallery = insights.connectorgallery
                    Text(connectorgallery.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Suggested")): \(connectorgallery.suggestions.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Tiles")): \(connectorgallery.tiles.count) · \(L10n.tr("Sign in")) \(connectorgallery.how.slack)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let vaultshelf = insights.vaultshelf
                    Text(vaultshelf.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tab")): \(vaultshelf.tab) · \(L10n.tr("Listed")) \(vaultshelf.listed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Key name")): \(vaultshelf.keyName.isEmpty ? "—" : vaultshelf.keyName) · \(vaultshelf.website ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let routineboard = insights.routineboard
                    Text(routineboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Live")): \(routineboard.counts.active) · \(L10n.tr("Paused")) \(routineboard.counts.paused) · \(L10n.tr("Next")) \(routineboard.next.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Runs")): \(routineboard.caption.kind) · \(L10n.tr("Ticks")) \(routineboard.ticks.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let settingsboard = insights.settingsboard
                    Text(settingsboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sections")): \(settingsboard.count) · \(L10n.tr("Groups")) \(settingsboard.groupsCount)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Personal")): \(settingsboard.personal.main.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatrows = insights.chatrows
                    Text(chatrows.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Words")): \(Int(chatrows.text.name[0])) / \(Int(chatrows.text.name[1])) · \(L10n.tr("Reactions")) \(chatrows.pills.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pins")): \(chatrows.pins.count) · \(chatrows.title.isEmpty ? "—" : chatrows.title)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let yousky = insights.yousky
                    Text(yousky.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Reach")): \(Int(yousky.reach)) · \(L10n.tr("Density")) \(String(format: "%.2f", yousky.pulling.dens))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Armed")): \(yousky.armed.at ? L10n.tr("Yes") : L10n.tr("No")) · \(Int(yousky.geometry.cells)) \(L10n.tr("cells"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dashboardboard = insights.dashboardboard
                    Text(dashboardboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(dashboardboard.rowSizes.map(String.init).joined(separator: " · ")) · \(L10n.tr("Phase")) \(dashboardboard.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Numbers")): \(dashboardboard.numbers.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let videocontrols = insights.videocontrols
                    Text(videocontrols.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Clock")): \(videocontrols.time) · \(L10n.tr("Track")) \(String(format: "%.2f", videocontrols.track.half))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rest")): \(videocontrols.rest ? L10n.tr("Yes") : L10n.tr("No")) · \(L10n.tr("Step")) \(Int(videocontrols.stepSize))s").font(.footnote).foregroundStyle(Palette.tertiary)
                    let issueboard = insights.issueboard
                    Text(issueboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sections")): \(issueboard.sections.count) · \(L10n.tr("Tasks")) \(issueboard.tasks.reduce(0) { $0 + $1.items })").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Title")): \(issueboard.title) · \(L10n.tr("Late")) \(issueboard.late ? L10n.tr("Yes") : L10n.tr("No"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicegesture = insights.voicegesture
                    Text(voicegesture.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Columns")): \(voicegesture.played.count) · \(L10n.tr("Level")) \(String(format: "%.2f", voicegesture.levels.loud))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Retry")): \(voicegesture.retry.first ?? 0)ms · \(voicegesture.verdict.ok)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let codesessions = insights.codesessions
                    Text(codesessions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Repos")): \(codesessions.groups.map(\.repo).joined(separator: ", ")) · \(L10n.tr("Branch")) \(codesessions.branch)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Stats")): \(codesessions.stats.words ?? "—") · \(L10n.tr("Files")) \(codesessions.folders.top.files.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let screenviewport = insights.screenviewport
                    Text(screenviewport.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Fit")): \(String(format: "%.2f", screenviewport.fit)) · \(L10n.tr("Control")) \(String(format: "%.2f", screenviewport.control))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Desktop")): \(Int(screenviewport.desk.w)) × \(Int(screenviewport.desk.h)) · \(screenviewport.press.act ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let memberinvites = insights.memberinvites
                    Text(memberinvites.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pending")): \(memberinvites.pending) · \(L10n.tr("Addresses")) \(memberinvites.addresses.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Inviters")): \(memberinvites.inviters.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dockplaces = insights.dockplaces
                    Text(dockplaces.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tabs")): \(dockplaces.dock.joined(separator: ", ")) · \(L10n.tr("Sheets")) \(dockplaces.sheets.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Menu")): \(dockplaces.menu.joined(separator: ", ")) · \(L10n.tr("Place")) \(dockplaces.places.here.kind)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let reminders = insights.reminders
                    Text(reminders.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Quick times")): \(reminders.presets.map(\.preset).joined(separator: ", ")) · \(L10n.tr("Clock")) \(reminders.clock)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("ISO")): \(reminders.iso)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let wiki = insights.wiki
                    Text(wiki.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pinned")): \(wiki.home.pinned.joined(separator: ", ")) · \(L10n.tr("Pages")) \(wiki.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Folders")): \(wiki.folders.joined(separator: ", ")) · \(L10n.tr("Continue")) \(wiki.continueWith.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let constellation = insights.constellation
                    Text(constellation.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Most linked")): \(constellation.mostLinked ?? "—") · \(L10n.tr("Memory stars")) \(constellation.memory.stars.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Wiki stars")): \(constellation.wiki.stars.count) · \(L10n.tr("Strongest")) \(constellation.strongest.stars) ★ / \(constellation.strongest.links) links").font(.footnote).foregroundStyle(Palette.tertiary)
                    let accountform = insights.accountform
                    Text(accountform.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("@\(accountform.handles.normalized) · \(L10n.tr("Issues")) \(accountform.issues) · \(L10n.tr("Conversations")) \(accountform.conversations.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Name")): \(accountform.changes.name ?? "—") · \(L10n.tr("Timezone")) \(accountform.changes.timezone ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let colorpick = insights.colorpick
                    Text(colorpick.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Red")): \(colorpick.colors.red.hex) → \(colorpick.tiles.red.top) · \(L10n.tr("Half mix")) \(colorpick.mix.half)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("White luminance")): \(String(format: "%.3f", colorpick.luminance.white)) · \(L10n.tr("Steps")) \(String(format: "%.2f", colorpick.steps.step))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentedit = insights.agentedit
                    Text(agentedit.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Look")): \(agentedit.looks.preset.color) · \(agentedit.looks.preset.eyes) · \(agentedit.looks.preset.accessory) · \(L10n.tr("Shuffled")) \(agentedit.looks.shuffled.color)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("First step")): \(agentedit.steps.first ?? "—") · \(L10n.tr("Depth")) \(agentedit.depth)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let dashboardkinds = insights.dashboardkinds
                    Text(dashboardkinds.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Funnel")): \(dashboardkinds.funnel.count) steps · \(L10n.tr("Calendar")) \(dashboardkinds.grid.weeks) weeks / \(dashboardkinds.grid.cells.count) cells").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Parts")): \(dashboardkinds.parts.map { $0.label + " " + String($0.pct) + "%" }.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let teamboard = insights.teamboard
                    Text(teamboard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sectors")): \(teamboard.sections.map { $0.title ?? $0.key }.joined(separator: ", ")) · \(L10n.tr("Rows")) \(teamboard.rows.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Chart")): \(teamboard.chart.map { $0.title ?? $0.key }.joined(separator: ", ")) · \(L10n.tr("Map")) \(teamboard.map.map { $0.title ?? $0.key }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sheetedit = insights.sheetedit
                    Text(sheetedit.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Formula")): \(sheetedit.insert.text) → \(sheetedit.insert.swapped) · \(L10n.tr("Cell")) \(sheetedit.labels.cell)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Box")): \(sheetedit.labels.box) · \(L10n.tr("Lines")) \(sheetedit.segments.count / 4) · \(L10n.tr("Keys")) \(sheetedit.keys.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let devicenotices = insights.devicenotices
                    Text(devicenotices.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Device")): \(devicenotices.notices.join?.device ?? "—") · \(L10n.tr("Tool")) \(devicenotices.notices.tool?.tool ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(devicenotices.waits.waiting?.device ?? "—") · \(L10n.tr("Hosts")) \(devicenotices.devices.hosts.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let presence = insights.presence
                    Text(presence.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Draft")): \(presence.draft.availability) · \(presence.draft.emoji ?? "") \(presence.draft.text) · \(presence.suggestion ? "✓" : "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Faces")): \(presence.faces.working) · \(presence.faces.waiting) · \(presence.faces.noAi) · \(L10n.tr("Words")) \(presence.words.idle)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let docedit = insights.docedit
                    Text(docedit.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Runs")): \(docedit.runs.text) → \(docedit.runs.slice) · \(L10n.tr("Styles")) \(docedit.styles.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Numbers")): \(docedit.blocks.numbers.map { $0.id + ":" + String($0.number) }.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveroom = insights.liveroom
                    Text(liveroom.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Status")): \(liveroom.statuses.saved) · \(liveroom.statuses.saving) · \(liveroom.statuses.kept) · \(L10n.tr("Here")) \(liveroom.here.shown.map { $0.name }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Where")): \(liveroom.wheres.range.label ?? liveroom.wheres.range.kind) · \(L10n.tr("Office")) \(liveroom.office.sheets) / \(liveroom.office.deck) / \(liveroom.office.word)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveroutes = insights.liveroutes
                    Text(liveroutes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Screens")): \(liveroutes.screens.map { $0.kind + " → " + $0.screen }.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Slide")): \(liveroutes.routes.slide.pathname) · \(L10n.tr("Presenting")) \(liveroutes.routes.showAt.params["at"] ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let toolreview = insights.toolreview
                    Text(toolreview.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Steps")): \(toolreview.steps.catalog.joined(separator: " → ")) · \(L10n.tr("Pending")) \(toolreview.pending)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Subjects")): \(toolreview.subjects.map { $0.label }.joined(separator: ", ")) · \(L10n.tr("Chosen")) \(toolreview.state.chosen)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatpeek = insights.chatpeek
                    Text(chatpeek.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pull")): \(String(format: "%.0f", chatpeek.pull.past)) · \(L10n.tr("Who")) \(chatpeek.who.dm ?? chatpeek.who.last ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Team")): \(chatpeek.team.peekers.joined(separator: ", ")) · \(L10n.tr("Faces")) \(chatpeek.team.wide.faces)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let waitingnow = insights.waitingnow
                    Text(waitingnow.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Waiting")): \(waitingnow.count) · \(waitingnow.stack.first?.title ?? "—") · \(L10n.tr("Greeting")) \(waitingnow.greeting.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Finished")): \(waitingnow.finished.map { $0.what ?? $0.kind }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let authinvites = insights.authinvites
                    Text(authinvites.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Token")): \(authinvites.tokens.good ? "ok" : "—") · \(L10n.tr("Email invite")) \(authinvites.invites.email?.kind ?? "—") · \(L10n.tr("After sign-in")) \(authinvites.invites.afterLink?.kind ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Steps")): \(authinvites.steps.joined(separator: " → ")) · \(L10n.tr("Where")) \(authinvites.whereTo.own)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatsarrange = insights.chatsarrange
                    Text(chatsarrange.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Order")): \(chatsarrange.parsed.layout.order.joined(separator: " → ")) · \(L10n.tr("Hidden")) \(chatsarrange.parsed.layout.hidden.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("First chat")): \(chatsarrange.chats.first?.channelId ?? "—") · \(L10n.tr("Handoff")) \(chatsarrange.handoffs.toPush?.kind ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let teamlines = insights.teamlines
                    Text(teamlines.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Waiting")): \(teamlines.waiting.map { $0.agentName }.joined(separator: ", ")) · \(L10n.tr("Working")) \(teamlines.working.map { $0.agentName }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Free")): \(teamlines.free.map { $0.agentName }.joined(separator: ", ")) · \(L10n.tr("Spend")) \(teamlines.spend.money.kind) \(String(format: "%.2f", teamlines.spend.money.fraction))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let signinsteps = insights.signinsteps
                    Text(signinsteps.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Steps")): \(signinsteps.steps.joined(separator: " → ")) · \(L10n.tr("Path")) \(signinsteps.step.path) · \(L10n.tr("Depth")) \(signinsteps.depth.two)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Threads")): \(signinsteps.threads.working.joined(separator: ", ")) · \(signinsteps.threads.prompt)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pickersections = insights.pickersections
                    Text(pickersections.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sections")): \(pickersections.sections.map { $0.title ?? $0.key }.joined(separator: ", ")) · \(L10n.tr("Levels")) \(pickersections.levels.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Connectors")): \(pickersections.hrefs.root) · \(L10n.tr("Search from")) \(pickersections.searchFrom)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let missiontrack = insights.missiontrack
                    Text(missiontrack.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Track")): \(missiontrack.track.items.joined(separator: " · ")) · \(L10n.tr("Progress")) \(missiontrack.progress.items.first ?? 0) / \(missiontrack.progress.items.count > 1 ? missiontrack.progress.items[1] : 0)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(missiontrack.mission.waiting) · \(L10n.tr("Sessions")) \(missiontrack.sessions.live.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pixelstrips = insights.pixelstrips
                    Text(pixelstrips.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Strip")): \(pixelstrips.strip.width) · \(pixelstrips.strip.cells) cells · \(L10n.tr("Month")) \(pixelstrips.month.now.days) days / \(pixelstrips.month.cells) cells").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Colors")): \(pixelstrips.strip.runs.map { $0.color }.joined(separator: ", ")) · \(L10n.tr("Sprite")) \(pixelstrips.tones.spriteSky)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let importphone = insights.importphone
                    Text(importphone.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Agents")): \(importphone.agents.map { $0.name }.joined(separator: ", ")) · \(L10n.tr("Arrived")) \(importphone.counts.done) / \(importphone.counts.total)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Coming")): \(importphone.groups.map { "\($0.kind) \($0.coming)/\($0.total)" }.joined(separator: " · ")) · \(L10n.tr("Landing")) \(importphone.landing.single?.href ?? L10n.tr("Agents"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let taskmanager = insights.taskmanager
                    Text(taskmanager.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Working")): \(taskmanager.agent.working) · \(L10n.tr("Waiting")) \(taskmanager.agent.waiting) · \(L10n.tr("On you")) \(taskmanager.grouped.you.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Busy")): \(taskmanager.busy.joined(separator: ", ")) · \(L10n.tr("Badge")) \(taskmanager.badge.mark) \(taskmanager.badge.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let approvalcard = insights.approvalcard
                    Text(approvalcard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Requests")): \(approvalcard.card.joined(separator: ", ")) · \(L10n.tr("Waiting")) \(approvalcard.scope.waiting) / \(approvalcard.scope.ids.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Runs")): \(approvalcard.runs.map { $0.joined(separator: "+") }.joined(separator: " · ")) · \(L10n.tr("Phases")) \(approvalcard.phases.queued), \(approvalcard.phases.running)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let artifacts = insights.artifacts
                    Text(artifacts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kinds")): \(artifacts.kinds.joined(separator: ", ")) · \(L10n.tr("Files")) \(artifacts.refs.map { $0.kind }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Patch")): +\(artifacts.patch.counts.added)/-\(artifacts.patch.counts.removed) · \(L10n.tr("Download")) \(artifacts.names.document)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveblocks = insights.liveblocks
                    Text(liveblocks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Events")): \(liveblocks.events.ready?.type ?? "—") · \(L10n.tr("Poll")) \(liveblocks.poll.tallies.map { "\($0.label) \($0.voters.count)" }.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Answered")): \(liveblocks.poll.answered) · \(L10n.tr("Changes")) \(liveblocks.state.changesKeys.joined(separator: ", ")) · \(L10n.tr("Reconnect")) \(liveblocks.backoff.step4)/\(liveblocks.backoff.capped)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let fencedblocks = insights.fencedblocks
                    Text(fencedblocks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Chart")): \(fencedblocks.chart.kind) · \(fencedblocks.chart.title) · \(fencedblocks.point)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Value")): \(fencedblocks.value.money) · \(L10n.tr("Code")) \(fencedblocks.code.label) \(fencedblocks.code.lines.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let billingplans = insights.billingplans
                    Text(billingplans.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Holds")): \(billingplans.holds.joined(separator: ", ")) · \(L10n.tr("Paid")) \(billingplans.paid.plan ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Offer")): \(billingplans.offer?.name ?? "—") · \(L10n.tr("Discount")) \(billingplans.discount.map { "\($0.percent)%" } ?? "—") · \(L10n.tr("Move")) \(billingplans.move.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appshell = insights.appshell
                    Text(appshell.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Icons")): \(appshell.icons.joined(separator: ", ")) · \(L10n.tr("Default")) \(appshell.defaultIcon), \(appshell.phoneIcon)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Made")): \(appshell.madeId) · \(L10n.tr("Pages")) \(appshell.pages.count) · \(L10n.tr("Path")) \(appshell.paths.agent ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatnotices = insights.chatnotices
                    Text(chatnotices.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Notice")): \(chatnotices.notice?.kind ?? "—") · \(L10n.tr("Routine")) \(chatnotices.routine ?? "—") · \(L10n.tr("Handle")) \(chatnotices.handle ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Settled")): \(chatnotices.settled.joined(separator: ", ")) · \(L10n.tr("Stopped")) \(chatnotices.stopped?.byName ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let storagescopes = insights.storagescopes
                    Text(storagescopes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Providers")): \(storagescopes.providers.joined(separator: ", ")) · \(L10n.tr("Regions")) \(storagescopes.regions)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Groups")): \(storagescopes.groups.count) · \(L10n.tr("Granted")) \(storagescopes.summary.granted)/\(storagescopes.summary.total) · \(L10n.tr("Bucket")) \(storagescopes.inputs.r2.bucket)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatreach = insights.chatreach
                    Text(chatreach.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Usage")): \(chatreach.usage?.line.model ?? "—") \(chatreach.usage?.line.tokens ?? 0) · \(L10n.tr("Topic")) \(chatreach.topicsOf.dev)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Reach")): \(chatreach.reach.map { $0.handle }.joined(separator: ", ")) · \(L10n.tr("Handoffs")) \(chatreach.handoffs.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatcomposer = insights.chatcomposer
                    Text(chatcomposer.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("References")): \(chatcomposer.parts.map { $0.text }.joined()) · \(L10n.tr("Resolved")) \(chatcomposer.resolved?.id ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Query")): \(chatcomposer.query?.query ?? "—") · \(L10n.tr("Draft")) \(chatcomposer.drafts.refreshed?.text ?? "—") · \(L10n.tr("Fold")) \(chatcomposer.fold.map { "\($0.more) more" } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let usagelimits = insights.usagelimits
                    Text(usagelimits.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pause")): \(usagelimits.pause.map { "\($0.state) · \($0.percent)%" } ?? "—") · \(L10n.tr("Wait")) \(usagelimits.wait.map { String($0.count) } ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Fix")): \(usagelimits.fix.budget ?? usagelimits.fix.model ?? "—") · \(L10n.tr("Members")) \(usagelimits.members.full.map { $0.map { String($0) }.joined(separator: " / ") } ?? "—") · \(L10n.tr("Storage")) \(usagelimits.storage.level?.level ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let approvalwords = insights.approvalwords
                    Text(approvalwords.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Reads")): \(approvalwords.reads.scope ? "yes" : "no") · \(L10n.tr("Letter")) \(approvalwords.letter?.subject ?? "—") · \(L10n.tr("Values")) \(approvalwords.values.map { $0.first ?? "" }.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waits for")): \(approvalwords.waits.group ?? "—") · \(L10n.tr("Outcome")) \(approvalwords.outcome.covering)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let errorfacts = insights.errorfacts
                    Text(errorfacts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Unreachable")): \(errorfacts.unreachable.map { String($0) }.joined(separator: ", ")) · \(L10n.tr("Send")) \(errorfacts.send.waits ? "waits" : "fails")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Fix")): \(errorfacts.fix.model ?? errorfacts.fix.key ?? "—") · \(L10n.tr("Words")) \(errorfacts.words.reason ?? "—") · \(L10n.tr("Flags")) \(errorfacts.flagged.fraud ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let machinesetup = insights.machinesetup
                    Text(machinesetup.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Code")): \(machinesetup.codes.formatted) · \(L10n.tr("Pair")) \(machinesetup.commands.pair)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Location")): \(machinesetup.location.object ?? "—") · \(L10n.tr("Folder")) \(machinesetup.folders.name) · \(L10n.tr("Disk")) \(machinesetup.storage.map { "\($0.usedGb) / \($0.sizeGb) GB" } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let listslimits = insights.listslimits
                    Text(listslimits.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Context")): \(listslimits.context.sizes.joined(separator: ", ")) · \(L10n.tr("Within")) \(listslimits.context.within)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mine")): \(listslimits.owners.split.mine.joined(separator: ", ")) · \(L10n.tr("Retry")) \(listslimits.retry.busy ? "busy" : "no") \(listslimits.retry.delayProxy)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let auditrows = insights.auditrows
                    Text(auditrows.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Shows")): \(auditrows.shows.joined(separator: ", ")) · \(L10n.tr("About")) \(auditrows.row.hint ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Where")): \(auditrows.row.where ?? "—") · \(L10n.tr("Behind")) \(auditrows.behind.routine?.kind ?? "—") · \(L10n.tr("Outcome")) \(auditrows.outcomes.refused?.key ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let skilllinks = insights.skilllinks
                    Text(skilllinks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Picked")): \(skilllinks.picks.all.joined(separator: ", ")) · \(L10n.tr("Repo")) \(skilllinks.link.repo)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Hidden")): \(skilllinks.hidden?.connection ?? "—") · \(L10n.tr("Update")) \(skilllinks.update.waiting ?? "—") · \(L10n.tr("Changes")) \(skilllinks.changes.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let computerentry = insights.computerentry
                    Text(computerentry.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Available")): \(computerentry.entry["available"] ?? "—") · \(L10n.tr("Asks")) \(computerentry.entry["asks"] ?? "—") · \(computerentry.entry["driving"] ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Cause")): \(computerentry.cause) · \(L10n.tr("Stage")) \(computerentry.surface.available) · \(L10n.tr("Kind")) \(computerentry.kinds.cloud)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let clientvitals = insights.clientvitals
                    Text(clientvitals.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Lag")): \(clientvitals.lag.p95.map { String($0) } ?? "—") / \(clientvitals.lag.max.map { String($0) } ?? "—") ms · \(L10n.tr("First rows")) \(clientvitals.marks.rows.map { String($0) } ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Startup")): \(clientvitals.startup.measured.joined(separator: ", ")) · \(L10n.tr("Platforms")) \(clientvitals.platforms.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let accesslevels = insights.accesslevels
                    Text(accesslevels.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Levels")): \(accesslevels.levelList.joined(separator: ", ")) · \(L10n.tr("GitHub")) \(accesslevels.levels.github)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Resources")): \(accesslevels.resources.connectors) / \(accesslevels.resources.builtins) · \(L10n.tr("Files only")) \(accesslevels.words.sandboxRead) · \(L10n.tr("Next")) \(accesslevels.next.none)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appclients = insights.appclients
                    Text(appclients.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Server")): \(appclients.serverName) · \(appclients.tokenPlaceholder) · \(L10n.tr("Chat")) \(appclients.clients.chat)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Code")): \(appclients.clients.code) · \(appclients.commands.claudeCode)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentwork = insights.agentwork
                    Text(agentwork.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Working")): \(agentwork.line.working.text) · \(agentwork.line.working.time ?? "—") · \(L10n.tr("Helping")) \(agentwork.line.handing?.place?.name ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Times")): \(agentwork.times.minutes ?? "—") · \(agentwork.times.hours ?? "—") · \(L10n.tr("Returns")) \(agentwork.returns.faces.joined(separator: ", ")) · \(agentwork.thread.word)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentowners = insights.agentowners
                    Text(agentowners.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Role")): \(agentowners.owner.role.kind) · \(agentowners.owner.role.id ?? "—") · \(L10n.tr("Split")) \(agentowners.split.can) / \(agentowners.split.cannot)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Sectors")): \(agentowners.sectors.count) · \(L10n.tr("Outcome")) \(agentowners.outcome.done) · \(agentowners.outcome.partial) · \(agentowners.said.setKey)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let approvalreview = insights.approvalreview
                    Text(approvalreview.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Action")): \(approvalreview.kinds.merge.action) · \(approvalreview.kinds.merge.risk) · \(L10n.tr("Target")) \(approvalreview.target.repo ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Warning")): \(approvalreview.warning.warning ?? "—") · \(L10n.tr("Phase")) \(approvalreview.phase.asking ?? "—") · \(L10n.tr("Change")) \(approvalreview.change.kind ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let machineoutages = insights.machineoutages
                    Text(machineoutages.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Computer")): \(machineoutages.notice.computer) · \(machineoutages.notice.tasks) · \(L10n.tr("Visible")) \(machineoutages.visible.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Targets")): \(machineoutages.targets.enabled) / \(machineoutages.targets.count) · \(L10n.tr("Default")) \(machineoutages.keys.default ?? "—") · \(machineoutages.waits.offline ? "offline" : "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let routineview = insights.routineview
                    Text(routineview.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pixel")): \(routineview.pixels.first?.status ?? "—") · \(routineview.pixels.count) · \(L10n.tr("Outcome")) \(routineview.outcomes.waiting.key)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Fix")): \(routineview.fix.resume ?? "—") · \(L10n.tr("Week")) \(routineview.health.week.first?.key ?? "—") · \(L10n.tr("Per day")) \(routineview.perDay.hourly) · \(routineview.perDay.cron)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let deletion = insights.deletion
                    Text(deletion.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Banner")): \(deletion.deletion.banner) · \(L10n.tr("Deletable")) \(deletion.workspaces.deletable.count) · \(deletion.workspaces.other.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Frozen")): \(deletion.settings.frozen ? "yes" : "no") · \(L10n.tr("Proof")) \(deletion.proof.email) · \(deletion.ways.org.people)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let computerqueue = insights.computerqueue
                    Text(computerqueue.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Working")): \(computerqueue.queue.working) · \(computerqueue.queue.waiting) · \(L10n.tr("Purpose")) \(computerqueue.purpose.you.key)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Left")): \(computerqueue.left.left?.key ?? "—") · \(L10n.tr("All started")) \(computerqueue.allStarted.map { String($0) } ?? "—") · \(L10n.tr("Fan")) \(computerqueue.fan.out.map { String($0.called) } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentbrain = insights.agentbrain
                    Text(agentbrain.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Default")): \(agentbrain.defaultAutonomy) · \(L10n.tr("Setup")) \(agentbrain.setup.computer?.model ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Now")): \(agentbrain.results.outcome.done) · \(agentbrain.results.outcome.missed) · \(L10n.tr("Start")) \(agentbrain.start.computer?.computer ?? "—") · \(agentbrain.facts.list.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let longwork = insights.longwork
                    Text(longwork.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Working")): \(longwork.lines.working.key) · \(longwork.lines.working.values["minutes"] ?? "—") · \(L10n.tr("Duration")) \(longwork.duration.minutes.key)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Waiting")): \(longwork.lines.asking.key) · \(L10n.tr("Status")) \(longwork.status.two.key) · \(L10n.tr("Blocked")) \(longwork.blocked.paused?.key ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let righthand = insights.righthand
                    Text(righthand.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Name")): \(righthand.defaultName) · \(L10n.tr("Right hand")) \(righthand.flags.rightHand ? "yes" : "no") · \(L10n.tr("Memory")) \(righthand.memory.count) / \(righthand.memory.first?.items.count ?? 0)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Yours")): \(righthand.mine.own?.kind ?? righthand.mine.key?.kind ?? "—") · \(L10n.tr("Cards")) \(righthand.cards.connect.first ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let onboarding = insights.onboarding
                    Text(onboarding.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Presets")): \(onboarding.presets.map(\.id).joined(separator: ", ")) · \(L10n.tr("Step")) \(onboarding.rail.area.at) / \(onboarding.rail.celebrate.at)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Count")): \(onboarding.count.agent?.map { String($0) }.joined(separator: " / ") ?? "—") · \(L10n.tr("Phone")) \(onboarding.phone.open.at) · \(L10n.tr("Landing")) \(onboarding.landing.skipped)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let rolesmatrix = insights.rolesmatrix
                    Text(rolesmatrix.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Max")): \(rolesmatrix.limits.max) · \(L10n.tr("Computers")) \(rolesmatrix.computers.level) / \(rolesmatrix.computers.base)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Agents")): \(rolesmatrix.state.agents.own) · \(rolesmatrix.state.agents.level) · \(L10n.tr("Channels")) \(rolesmatrix.channels.kind) · \(rolesmatrix.summary.order.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let audience = insights.audience
                    Text(audience.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Mode")): \(audience.modes.joined(separator: ", ")) · \(L10n.tr("People")) \(audience.audience.people.userIds.joined(separator: ", ")) / \(audience.audience.people.roleIds.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Can talk")): \(audience.flags.agent.canTalk ? L10n.tr("Yes") : L10n.tr("No")) · \(L10n.tr("Call in")) \(audience.call.member ?? "—") · \(L10n.tr("Hidden")) \(audience.hidden.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let timeline = insights.timeline
                    Text(timeline.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(timeline.counts.rows) · \(L10n.tr("Days")) \(timeline.counts.days) · \(L10n.tr("Grouped")) \(timeline.keys.grouped) · \(L10n.tr("Quoted")) \(timeline.keys.quoted)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pending")): \(timeline.keys.pending) · \(L10n.tr("Last")) \(timeline.posted.last ?? "—") · \(L10n.tr("Order")) \(timeline.order.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let threadranges = insights.threadranges
                    Text(threadranges.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Suggestion")): \(threadranges.suggested.map { "\($0.first) → \($0.last)" } ?? "—") · \(threadranges.span) · \(L10n.tr("Work")) \(threadranges.threads.work)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Selected")): \(threadranges.selection.count) · \(L10n.tr("Hidden")) \(threadranges.hidden.count) · \(threadranges.threads.chips.joined(separator: ", ")) · \(threadranges.title)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicenotes = insights.voicenotes
                    Text(voicenotes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Clip")): \(voicenotes.voice.clock) · \(voicenotes.voice.expired ? L10n.tr("Expired") : L10n.tr("Kept")) · \(L10n.tr("Typed")) \(voicenotes.parts.typed.isEmpty ? "—" : voicenotes.parts.typed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Limits")): \(voicenotes.limits.minMs) – \(voicenotes.limits.maxMs) ms · \(L10n.tr("Wave")) \(voicenotes.wave.count) · \(voicenotes.checks.kept)x · \(voicenotes.store.path)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let quotepassages = insights.quotepassages
                    Text(quotepassages.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Passage")): \(quotepassages.passage.split(separator: "\n").first.map(String.init) ?? "—") · \(L10n.tr("Lines")) \(quotepassages.inserted.text.split(separator: "\n").count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Remembered")): \(quotepassages.remember.count) · \(quotepassages.remember.drafts) \(L10n.tr("Drafts")) · \(L10n.tr("Posted")) \(quotepassages.posted.count) · \(quotepassages.limits.maxQuotes) / \(quotepassages.limits.chars)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let channelrefs = insights.channelrefs
                    Text(channelrefs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Names")): \(channelrefs.names.joined(separator: ", ")) · #\(channelrefs.query.query) · \(L10n.tr("Caret")) \(channelrefs.written.caret)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Options")): \(channelrefs.options.joined(separator: ", ")) · \(L10n.tr("Stored")) \(channelrefs.stored ?? "—") · \(L10n.tr("At")) \(channelrefs.at.map { "\($0.start) · \($0.name)" } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let linkpills = insights.linkpills
                    Text(linkpills.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Address")): \(linkpills.pull?.text ?? "—") · \(linkpills.pull?.service ?? "—") \(linkpills.pull?.kind ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Repository")): \(linkpills.repo ?? "—") · \(linkpills.sheet ?? "—") · \(linkpills.customer ?? "—") · \(linkpills.limits.services) / \(linkpills.limits.pages)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let msgmarks = insights.msgmarks
                    Text(msgmarks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Unread")): \(msgmarks.totals.all) · \(msgmarks.totals.badge) · \(msgmarks.totals.dms) \(L10n.tr("DMs")) · \(msgmarks.totals.mentions) \(L10n.tr("Mentions"))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Threads")): \(msgmarks.threads.count) · \(L10n.tr("Waiting")) \(msgmarks.threads.waiting) · \(L10n.tr("Seen")) \(msgmarks.seen.id ?? "—") · \(L10n.tr("Title")) \(msgmarks.titles.first)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let consultations = insights.consultations
                    Text(consultations.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Subject")): \(consultations.subject) · \(consultations.times.live.key) \(consultations.times.live.time)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Consulted")): \(consultations.consultations.count) · \(L10n.tr("Answered")) \(consultations.consultations.filter(\.answered).count) · \(L10n.tr("Preview")) \(consultations.preview)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chartspec = insights.chartspec
                    Text(chartspec.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Spec")): \(chartspec.spec.title) · \(chartspec.spec.kind) · \(chartspec.point)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Values")): \(chartspec.values.joined(separator: " · ")) · \(L10n.tr("Segments")) \(chartspec.segments.count) · \(L10n.tr("Number")) \(chartspec.number.value.map { String($0) } ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let choicecards = insights.choicecards
                    Text(choicecards.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Letters")): \(choicecards.letters.joined(separator: " ")) · \(L10n.tr("Step")) \(choicecards.first.step) / \(choicecards.questions.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Picks")): \(choicecards.second.picks.map { $0.map(String.init) ?? "—" }.joined(separator: " · ")) · \(L10n.tr("Reply")) \(choicecards.reply.rows?.count ?? 0)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let recents = insights.recents
                    Text(recents.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Places")): \(recents.places.map(\.name).joined(separator: " · ")) · \(L10n.tr("Load")) \(recents.conversations.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Visit")): \(recents.visit.told.joined(separator: " · ")) · \(L10n.tr("Sidebar")) \(recents.sidebar.recent.count) · \(recents.list.all.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let msglength = insights.msglength
                    Text(msglength.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Limits")): \(msglength.limits.max) · \(L10n.tr("Counted")) \(msglength.sizes.counted) · \(L10n.tr("Clipped")) \(msglength.long.clipped.map(String.init) ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Whole")): \(msglength.shown.joined(separator: ", ")) · \(L10n.tr("Answers")) \(msglength.answers.afterMine.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let scopegroups = insights.scopegroups
                    Text(scopegroups.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Groups")): \(scopegroups.groups.map(\.name).joined(separator: " · ")) · \(L10n.tr("Granted")) \(scopegroups.summary.granted) / \(scopegroups.summary.total)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Gated")): \(scopegroups.summary.rows.flatMap(\.gated).joined(separator: ", ")) · \(L10n.tr("Brands")) \(scopegroups.brands.joined(separator: " · ")) · \(scopegroups.keys.grant)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let guards = insights.guards
                    Text(guards.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Redirect")): \(guards.redirects.ok ?? "—") · \(L10n.tr("Sign in")) \(guards.signin.path)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Leads")): \(guards.signin.invite.map { "\($0.kind) \($0.value)" } ?? "—") · \(L10n.tr("Workspace")) \(guards.workspaces.landing.kind) · \(L10n.tr("Proofs")) \(guards.limits.proofChars)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let tablecells = insights.tablecells
                    Text(tablecells.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Columns")): \(tablecells.kinds.joined(separator: " · ")) · \(L10n.tr("Cell")) \(tablecells.read.text) · \(L10n.tr("Site")) \(tablecells.sites.github ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Preview")): \(tablecells.limits.preview) · \(tablecells.limits.previewed) · \(L10n.tr("Clipboard")) \(tablecells.tsv.split(separator: "\n").first.map(String.init) ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let msrefs = insights.msrefs
                    Text(msrefs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Link")): \(msrefs.paths.thread) · \(L10n.tr("Quote")) \(msrefs.excerpt.short)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Reply")): \(msrefs.reply.author) \(msrefs.reply.name) · \(msrefs.reply.media ?? "—") · \(L10n.tr("File")) \(msrefs.paths.file)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let retries = insights.retries
                    Text(retries.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Steps")): \(retries.steps.map(String.init).joined(separator: " · ")) · \(L10n.tr("Tries")) \(retries.limits.busy) / \(retries.limits.restart)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Reason")): \(retries.reasons.reason) · \(L10n.tr("Wait")) \(retries.waits.map(String.init).joined(separator: " · ")) ms").font(.footnote).foregroundStyle(Palette.tertiary)
                    let powerlid = insights.powerlid
                    Text(powerlid.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(powerlid.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rule")): \(powerlid.rule ? L10n.tr("Installed") : L10n.tr("None"))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let tailnet = insights.tailnet
                    Text(tailnet.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hosts")): \(tailnet.hosts)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("DNS")): \(tailnet.dns)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let freeday = insights.freeday
                    Text(freeday.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(freeday.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Bots")): \(freeday.bots)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let teachsteps = insights.teachsteps
                    Text(teachsteps.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Steps")): \(teachsteps.steps)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Place")): \(teachsteps.place)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentprofiles = insights.agentprofiles
                    Text(agentprofiles.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Profiles")): \(agentprofiles.profiles)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Claude")): \(agentprofiles.claude)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let msgsearch = insights.msgsearch
                    Text(msgsearch.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hits")): \(msgsearch.hits)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text(msgsearch.snippet).font(.footnote).foregroundStyle(Palette.tertiary)
                    let voicetext = insights.voicetext
                    Text(voicetext.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Words")): \(voicetext.words)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Seconds")): \(voicetext.seconds)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let docblocks = insights.docblocks
                    Text(docblocks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Blocks")): \(docblocks.blocks)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Images")): \(docblocks.images)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let slidelayout = insights.slidelayout
                    Text(slidelayout.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Slides")): \(slidelayout.slides)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Kind")): \(slidelayout.kind)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sidethreads = insights.sidethreads
                    Text(sidethreads.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Threads")): \(sidethreads.threads)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Live")): \(sidethreads.live)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let docsheets = insights.docsheets
                    Text(docsheets.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sheets")): \(docsheets.sheets)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rows")): \(docsheets.rows)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let worknotes = insights.worknotes
                    Text(worknotes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sent")): \(worknotes.sent)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Left")): \(worknotes.left)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let docmake = insights.docmake
                    Text(docmake.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Made")): \(docmake.made)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Images")): \(docmake.images)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let todaydigest = insights.todaydigest
                    Text(todaydigest.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Needs you")): \(todaydigest.needs)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Finished")): \(todaydigest.done)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let handoffs = insights.handoffs
                    Text(handoffs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hops")): \(handoffs.hops)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Bots")): \(handoffs.bots)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let chatgoals = insights.chatgoals
                    Text(chatgoals.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Goals")): \(chatgoals.goals)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Used")): \(chatgoals.percent)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let usagesources = insights.usagesources
                    Text(usagesources.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Sources")): \(usagesources.sources)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Logs")): \(usagesources.logs)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let usagedb = insights.usagedb
                    Text(usagedb.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(usagedb.rows)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Databases")): \(usagedb.databases)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let usagelogs = insights.usagelogs
                    Text(usagelogs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Models")): \(usagelogs.models)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Cost")): $\(String(format: "%.2f", usagelogs.cost))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let phonepush = insights.phonepush
                    Text(phonepush.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Devices")): \(phonepush.devices)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Queue")): \(phonepush.queue)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let osnotices = insights.osnotices
                    Text(osnotices.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Access")): \(osnotices.access)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Channel")): \(osnotices.channel)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let loginscopes = insights.loginscopes
                    Text(loginscopes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Mode")): \(loginscopes.mode)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Scope")): \(loginscopes.scope)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let planlimits = insights.planlimits
                    Text(planlimits.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Windows")): \(planlimits.windows)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("State")): \(planlimits.state)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let files = insights.filestore
                    Text(files.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Files")): \(files.files)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pages")): \(files.pages)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let skills = insights.skilllibrary
                    Text(skills.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Skills")): \(skills.skills)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Taught")): \(skills.taught)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let acpregistry = insights.acpregistry
                    Text(acpregistry.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Install")): \(acpregistry.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Agents")): \(acpregistry.agents)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentcursor = insights.agentcursor
                    Text(agentcursor.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Support")): \(agentcursor.support)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Glide")): \(agentcursor.glide)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let telegramshared = insights.telegramshared
                    Text(telegramshared.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Channels")): \(telegramshared.channels)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Updates")): \(telegramshared.updates)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let botbundle = insights.botbundle
                    Text(botbundle.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Threads")): \(botbundle.threads)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Files")): \(botbundle.files)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let backupfile = insights.backupfile
                    Text(backupfile.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Frames")): \(backupfile.frames)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Safe")): \(backupfile.safe)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let backups = insights.backups
                    Text(backups.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Candidates")): \(backups.candidates)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Picked")): \(backups.picked)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let botscreens = insights.botscreens
                    Text(botscreens.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Screens")): \(botscreens.screens)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Awake")): \(botscreens.awake)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentsetup = insights.agentsetup
                    Text(agentsetup.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(agentsetup.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Progress")): \(agentsetup.progress)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agentinput = insights.agentinput
                    Text(agentinput.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kind")): \(agentinput.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Options")): \(agentinput.options)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let characters = insights.characters
                    Text(characters.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Count")): \(characters.count)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Agent")): \(characters.agent)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let updateresume = insights.updateresume
                    Text(updateresume.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Verdict")): \(updateresume.verdict)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Queued")): \(updateresume.queued)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appupdate = insights.appupdate
                    Text(appupdate.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(appupdate.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Percent")): \(appupdate.percent)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cloudexport = insights.cloudexport
                    Text(cloudexport.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Entries")): \(cloudexport.entries)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Method")): \(cloudexport.method)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mochigeometry = insights.mochigeometry
                    Text(mochigeometry.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Eyes")): \(mochigeometry.eyes)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Points")): \(mochigeometry.points)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let devicelogin = insights.devicelogin
                    Text(devicelogin.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(devicelogin.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Code")): \(devicelogin.code)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appsdir = insights.appsdir
                    Text(appsdir.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Listed")): \(appsdir.listed)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Unlisted")): \(appsdir.unlisted)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cloudpages = insights.cloudpages
                    Text(cloudpages.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pages")): \(cloudpages.pages)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Hash")): \(cloudpages.hash)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cloudfiles = insights.cloudfiles
                    Text(cloudfiles.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Copies")): \(cloudfiles.copies)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Size")): \(cloudfiles.size)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let analytics = insights.analytics
                    Text(analytics.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Queued")): \(analytics.queued)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Flush at")): \(analytics.flush)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let credit = insights.credit
                    Text(credit.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(credit.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Line")): \(credit.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mailplan = insights.mailplan
                    Text(mailplan.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Phase")): \(mailplan.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Status")): \(mailplan.status)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let ogg = insights.ogg
                    Text(ogg.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pages")): \(ogg.pages)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Duration")): \(ogg.ms) ms").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cloudcache = insights.cloudcache
                    Text(cloudcache.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Keys")): \(cloudcache.keys)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pruned")): \(cloudcache.pruned)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let diffcard = insights.diffcard
                    Text(diffcard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("File")): \(diffcard.file)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Lines")): \(diffcard.lines)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let authreturn = insights.authreturn
                    Text(authreturn.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Port")): \(authreturn.port)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Path")): \(authreturn.path)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pcmaudio = insights.pcmaudio
                    Text(pcmaudio.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rate")): \(pcmaudio.rate)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Duration")): \(pcmaudio.duration)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mcpbridge = insights.mcpbridge
                    Text(mcpbridge.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Keys")): \(mcpbridge.keys)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Port")): \(mcpbridge.port)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appaccounts = insights.appaccounts
                    Text(appaccounts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Accounts")): \(appaccounts.accounts)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Default")): \(appaccounts.default)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveframes = insights.liveframes
                    Text(liveframes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tiers")): \(liveframes.tiers)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Line")): \(liveframes.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let calendardetail = insights.calendardetail
                    Text(calendardetail.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Bookings")): \(calendardetail.bookings)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Range")): \(calendardetail.range)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let whatsnewview = insights.whatsnewview
                    Text(whatsnewview.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Items")): \(whatsnewview.items)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Stat")): \(whatsnewview.stat)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let forgecard = insights.forgecard
                    Text(forgecard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Providers")): \(forgecard.providers)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Section")): \(forgecard.section)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let integrationcards = insights.integrationcards
                    Text(integrationcards.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Integrations")): \(integrationcards.integrations)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Status")): \(integrationcards.label)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let flow = insights.flow
                    Text(flow.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Key id")): \(flow.id)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Clock")): \(flow.clock)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let viewrules = insights.viewrules
                    Text(viewrules.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Views")): \(viewrules.views)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Ticker")): \(viewrules.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let desktopframes = insights.desktopframes
                    Text(desktopframes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Awake")): \(desktopframes.awake)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Asleep")): \(desktopframes.asleep)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let hubthemes = insights.hubthemes
                    Text(hubthemes.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Themes")): \(hubthemes.themes)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Cast")): \(hubthemes.cast)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let fonts = insights.fonts
                    Text(fonts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Families")): \(fonts.families)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Script")): \(fonts.script)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let uploadcanvas = insights.uploadcanvas
                    Text(uploadcanvas.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Chips")): \(uploadcanvas.chips)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Button")): \(uploadcanvas.button)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let planpills = insights.planpills
                    Text(planpills.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Pills")): \(planpills.pills)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mode")): \(planpills.mode)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let minibots = insights.minibots
                    Text(minibots.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Minis")): \(minibots.minis)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Canvas")): \(minibots.canvas)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let ticker = insights.ticker
                    Text(ticker.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(ticker.rows)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Queue")): \(ticker.queue)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let recapphone = insights.recapphone
                    Text(recapphone.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Week")): \(recapphone.week)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Top agent")): \(recapphone.agent)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sharecard = insights.sharecard
                    Text(sharecard.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Canvas")): \(sharecard.width)×\(sharecard.height)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Week")): \(sharecard.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let frames = insights.frames
                    Text(frames.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Viewport")): \(frames.viewport)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Gate")): \(frames.gate)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let sounds = insights.sounds
                    Text(sounds.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Mochi")): \(sounds.mochi)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Volume")): \(sounds.volume)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let subscriptions = insights.subscriptions
                    Text(subscriptions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Ready")): \(subscriptions.ready)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Chip")): \(subscriptions.chip)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let uploadseq = insights.uploadseq
                    Text(uploadseq.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Phase")): \(uploadseq.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Progress")): \(uploadseq.progress)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let keycombos = insights.keycombos
                    Text(keycombos.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Max")): \(keycombos.max)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Combo")): \(keycombos.combo)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let calendar = insights.calendar
                    Text(calendar.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Bookings")): \(calendar.bookings)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Next")): \(calendar.next)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pillcolors = insights.pillcolors
                    Text(pillcolors.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Palette")): \(pillcolors.palette)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Color")): \(pillcolors.color)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let greeting = insights.greeting
                    Text(greeting.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("End")): \(greeting.end)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Auto-leave")): \(greeting.leave)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let wardrobe = insights.wardrobe
                    Text(wardrobe.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Season")): \(wardrobe.season)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Resolved")): \(wardrobe.resolved)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let islandagents = insights.islandagents
                    Text(islandagents.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Name")): \(islandagents.name)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Pill")): \(islandagents.pill)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let hooks = insights.hooks
                    Text(hooks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("View")): \(hooks.view)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Step")): \(hooks.step)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let fsm = insights.fsm
                    Text(fsm.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(fsm.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Entered")): \(fsm.entered)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let settingssearch = insights.settingssearch
                    Text(settingssearch.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hit")): \(settingssearch.hit)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Words")): \(settingssearch.words)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let updatestate = insights.updatestate
                    Text(updatestate.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Phase")): \(updatestate.phase)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Progress")): \(updatestate.progress)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let phonechat = insights.phonechat
                    Text(phonechat.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Provider")): \(phonechat.provider ?? "-")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Model")): \(phonechat.model ?? "-")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let state = insights.state
                    Text(state.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Task")): \(state.task)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Badges")): \(state.badges)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let launch = insights.launch
                    Text(launch.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Path")): \(launch.path)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Projects")): \(launch.projects)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let diff = insights.diff
                    Text(diff.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Added")): \(diff.added)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Removed")): \(diff.removed)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let plan = insights.plan
                    Text(plan.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Claude")): \(plan.claude)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Codex")): \(plan.codex)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let closed = insights.closed
                    Text(closed.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Claude")): \(closed.claude)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Music")): \(closed.music)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let anim = insights.anim
                    Text(anim.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Curve")): \(anim.curve)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Spring")): \(anim.spring)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let spotify = insights.spotify
                    Text(spotify.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Track")): \(spotify.track)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Position")): \(spotify.position)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mochidesktop = insights.mochidesktop
                    Text(mochidesktop.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Gaze")): \(mochidesktop.gaze)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Line")): \(mochidesktop.line)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let whatsnew = insights.whatsnew
                    Text(whatsnew.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Version")): \(whatsnew.version)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Title")): \(whatsnew.title)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let recap = insights.recap
                    Text(recap.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Monday")): \(recap.monday)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Duration")): \(recap.duration)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let islandlayout = insights.islandlayout
                    Text(islandlayout.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Panel")): \(islandlayout.panel)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Glow")): \(islandlayout.glow)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let coucoushortcuts = insights.coucoushortcuts
                    Text(coucoushortcuts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Keys")): \(coucoushortcuts.keys)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Action")): \(coucoushortcuts.action)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let pills = insights.pills
                    Text(pills.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Main")): \(pills.main)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Available")): \(pills.available)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let coucoumail = insights.coucoumail
                    Text(coucoumail.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Name")): \(coucoumail.name)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rule")): \(coucoumail.rule)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let whatsapp = insights.whatsapp
                    Text(whatsapp.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Preview")): \(whatsapp.preview)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Ago")): \(whatsapp.ago)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let aurora = insights.aurora
                    Text(aurora.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Ground")): \(aurora.ground)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Brightness")): \(aurora.brightness)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let github = insights.github
                    Text(github.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("PRs")): \(github.prs)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("CI")): \(github.ci.value)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let notices = insights.notices
                    Text(notices.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Text")): \(notices.text)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Priority")): \(notices.priority)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let replypolicy = insights.replypolicy
                    Text(replypolicy.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Verdict")): \(replypolicy.verdict)").font(.footnote).foregroundStyle(Palette.secondary)
                    let media = insights.media
                    Text(media.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Stickers")): \(media.stickers)").font(.footnote).foregroundStyle(Palette.secondary)
                    let mail = insights.mail
                    Text(mail.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Choice")): \(mail.choice)").font(.footnote).foregroundStyle(Palette.secondary)
                    let toollabels = insights.toollabels
                    Text(toollabels.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Key")): \(toollabels.key)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Label")): \(toollabels.label ?? "—")").font(.footnote).foregroundStyle(Palette.tertiary)
                    let contextblocks = insights.contextblocks
                    Text(contextblocks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Blocks")): \(contextblocks.blocks)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("No reply")): \(contextblocks.noReply)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let work = insights.work
                    Text(work.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Calls")): \(work.calls)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Duration")): \(work.duration)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let channelaccess = insights.channelaccess
                    Text(channelaccess.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Summary")): \(channelaccess.summaryLine)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Provider")): \(channelaccess.provider)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let layout = insights.layout
                    Text(layout.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Panes")): \(layout.panes)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Active")): \(layout.active)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let draftstash = insights.draftstash
                    Text(draftstash.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Entries")): \(draftstash.entries)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Title")): \(draftstash.title)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let service = insights.service
                    Text(service.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Unit")): \(service.unit)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Running")): \(service.running)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let plugins = insights.plugins
                    Text(plugins.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Root")): \(plugins.root)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Compatible")): \(plugins.compatible)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let csiterm = insights.csiterm
                    Text(csiterm.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Prefix")): \(csiterm.prefix.debugDescription)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Scroll")): \(csiterm.scroll.debugDescription)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let promptactions = insights.promptactions
                    Text(promptactions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Surface")): \(promptactions.surface ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("In flight")): \(promptactions.inFlight)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let botstore = insights.botstore
                    Text(botstore.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Valid")): \(botstore.valid)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Folder")): \(botstore.folder)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let modelprefs = insights.modelprefs
                    Text(modelprefs.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Default")): \(modelprefs.modelDefault)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Levels")): \(modelprefs.levels.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.tertiary)
                    let router = insights.router
                    Text(router.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Selected")): \(router.selected.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Strategy")): \(router.strategy)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let cmdpolicy = insights.cmdpolicy
                    Text(cmdpolicy.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Verdict")): \(cmdpolicy.verdict)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Read only")): \(cmdpolicy.readOnly)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let missions = insights.missions
                    Text(missions.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Cells")): \(missions.cells.joined(separator: " · "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Span")): \(missions.span)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let noai = insights.noai
                    Text(noai.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(noai.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Brain")): \(noai.brain)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let devices = insights.devices
                    Text(devices.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("All")): \(devices.all)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Look")): \(devices.look)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let vault = insights.vault
                    Text(vault.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Title")): \(vault.title)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Policy")): \(vault.policy)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let toolreplay = insights.toolreplay
                    Text(toolreplay.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kept")): \(toolreplay.kept)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Outcome")): \(toolreplay.outcome)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let secretcleanup = insights.secretcleanup
                    Text(secretcleanup.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Kind")): \(secretcleanup.kind)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Retry due")): \(secretcleanup.retryDue)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let avatar = insights.avatar
                    Text(avatar.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hex")): \(avatar.hex)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Contrast")): \(avatar.contrast)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let providers = insights.providers
                    Text(providers.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Keys")): \(providers.keys)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Guess")): \(providers.guess)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let plans = insights.plans
                    Text(plans.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Choice")): \(plans.choice)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Key plan")): \(plans.keyPlan)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let accounts = insights.accounts
                    Text(accounts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(accounts.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Action")): \(accounts.action)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let engine = insights.engine
                    Text(engine.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Engine")): \(engine.engine)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("State")): \(engine.state)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let brainpicker = insights.brainpicker
                    Text(brainpicker.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Groups")): \(brainpicker.groups.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Free")): \(brainpicker.free)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let approvalrules = insights.approvalrules
                    Text(approvalrules.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Tool")): \(approvalrules.tool)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rules")): \(approvalrules.rules)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let iteration = insights.iteration
                    Text(iteration.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Ghosts")): \(iteration.ghosts)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Restart")): \(iteration.restartLabel)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let rrule = insights.rrule
                    Text(rrule.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Cron")): \(rrule.cron ?? "—")").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Timezone")): \(rrule.timezone)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let autofill = insights.autofill
                    Text(autofill.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("OTP")): \(autofill.otp)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Best")): \(autofill.best)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let verify = insights.verify
                    Text(verify.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Evidence")): \(verify.evidence)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Action")): \(verify.nudgeLabel)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let contextpin = insights.contextpin
                    Text(contextpin.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Marker")): \(contextpin.marker)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Ratio")): \(contextpin.ratio)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let mdtables = insights.mdtables
                    Text(mdtables.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Rows")): \(mdtables.rows)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Layout")): \(mdtables.layout)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let contextselect = insights.contextselect
                    Text(contextselect.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Available")): \(contextselect.available)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Kept")): \(contextselect.kept)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let picker = insights.picker
                    Text(picker.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(picker.bar).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Used")): \(picker.used)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let palette = insights.palette
                    Text(palette.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Command")): \(palette.command)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Results")): \(palette.results)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let shortcuts = insights.shortcuts
                    Text(shortcuts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Modifier")): \(shortcuts.modifier)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Quote")): \(shortcuts.quote)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let evalextra = insights.evalextra
                    Text(evalextra.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Median")): \(evalextra.median)").font(.footnote).foregroundStyle(Palette.secondary)
                    let connextra = insights.connextra
                    Text(connextra.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Channels")): \(connextra.channels.joined(separator: ", "))").font(.footnote).foregroundStyle(Palette.secondary)
                    let searchextra = insights.searchextra
                    Text(searchextra.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Query")): \(searchextra.query)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Matched")): \(searchextra.matched)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let memoryctx = insights.memoryctx
                    Text(memoryctx.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(memoryctx.preview).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Hidden")): \(memoryctx.hidden)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let apierror = insights.apierror
                    Text(apierror.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(apierror.preview).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Class")): \(apierror.classLabel)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let history = insights.history
                    Text(history.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(history.preview).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Withheld")): \(history.withheld)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let review = insights.review
                    Text(review.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Mode")): \(review.mode)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Queued")): \(review.queued)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let blueprint = insights.blueprint
                    Text(blueprint.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Cron")): \(blueprint.cron)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Schedule")): \(blueprint.schedule)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let stream = insights.stream
                    Text(stream.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Held")): \(stream.held)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Chunks")): \(stream.chunks)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let i18n = insights.i18n
                    Text(i18n.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Intl")): \(i18n.intl)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Plural")): \(i18n.plural)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let quota = insights.quota
                    Text(quota.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Status")): \(quota.status)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Remaining")): \(quota.remaining)%").font(.footnote).foregroundStyle(Palette.tertiary)
                    let appearance = insights.appearance
                    Text(appearance.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Appearance")): \(appearance.appearance)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Body size")): \(appearance.bodySize)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let connstate = insights.connstate
                    Text(connstate.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(connstate.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    let evalResult = insights.eval
                    Text(evalResult.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Verdict")): \(evalResult.verdict)").font(.footnote).foregroundStyle(Palette.secondary)
                    let search = insights.search
                    Text(search.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Hits")): \(search.hits)").font(.footnote).foregroundStyle(Palette.secondary)
                    let mailtext = insights.mailtext
                    Text(mailtext.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Address")): \(mailtext.address)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Rows")): \(mailtext.rows)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let notify = insights.notify
                    Text(notify.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("State")): \(notify.state)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Failed")): \(notify.failed)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let markdown = insights.markdown
                    Text(markdown.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(markdown.preview).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mentions")): \(markdown.mentions)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let localfmt = insights.localfmt
                    Text(localfmt.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Weekday")): \(localfmt.weekday)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Tokens")): \(localfmt.tokens)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let textfmt = insights.textfmt
                    Text(textfmt.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Handle")): \(textfmt.handle)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Hidden marks")): \(textfmt.hidden)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agenteschat = insights.agenteschat
                    Text(agenteschat.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Window")): \(agenteschat.window)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Mode")): \(agenteschat.auto)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let openbot = insights.openbot
                    Text(openbot.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Effort")): \(openbot.effort)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Route")): \(openbot.route)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let opendots = insights.opendots
                    Text(opendots.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Container")): \(opendots.container)").font(.footnote).foregroundStyle(Palette.secondary)
                    let context = insights.context
                    Text(context.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Page states")): \(context.page)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Screenshots")): \(context.screenshots)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let liveness = insights.liveness
                    Text(liveness.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Delivery")): \(liveness.outcome)").font(.footnote).foregroundStyle(Palette.secondary)
                    let dictation = insights.dictation
                    Text(dictation.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Engine")): \(dictation.engine)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Model")): \(dictation.model)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let access = insights.access
                    Text(access.mode).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("Routing")): \(access.routing)").font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(access.collections, id: \.name) { item in
                        Text(item.name).font(.footnote).foregroundStyle(item.valid ? Palette.text : Palette.danger)
                    }
                    let blocks = insights.blocks
                    Text(blocks.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(blocks.origin).font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(blocks.blocks, id: \.kind) { item in
                        Text("\(item.says ? "â—" : "â—‹") \(item.text)").font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    let directory = insights.directory
                    Text(directory.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(directory.bar).font(.footnote).foregroundStyle(Palette.accent)
                    ForEach(directory.integrations, id: \.id) { item in
                        Text("\(item.name) Â· \(item.header)").font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    let prompts = insights.prompts
                    Text(prompts.model).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(prompts.price).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(prompts.context) Â· \(prompts.zone) Â· \(prompts.length)").font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(prompts.lines, id: \.self) { line in
                        Text(line).font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    let fresh = insights.fresh
                    Text(fresh.agent).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    ForEach(fresh.summary, id: \.key) { row in
                        Text("\(row.key): \(row.value)").font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    Text("\(fresh.titles.exec) Â· \(fresh.titles.write)").font(.footnote).foregroundStyle(Palette.tertiary)
                    let agent = insights.agent
                    Text(agent.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(agent.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(agent.lines, id: \.id) { item in
                        Text("\(item.set ? "â—" : "â—‹") \(item.label): \(item.detail)")
                            .font(.footnote).foregroundStyle(item.set ? Palette.text : Palette.secondary)
                    }
                    let conversation = insights.conversation
                    Text(conversation.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(conversation.line).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(conversation.kinds, id: \.kind) { kind in
                        HStack(spacing: 6) {
                            Text(kind.label).font(.footnote).foregroundStyle(Palette.secondary)
                            Text(kind.bar).font(.footnote).foregroundStyle(Palette.accent)
                            Text("\(kind.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let failures = insights.failures
                    if failures.total != "0" {
                        Text(failures.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                        ForEach(failures.categories, id: \.kind) { cat in
                            HStack(spacing: 6) {
                                Text(cat.kind).font(.footnote).foregroundStyle(Palette.secondary)
                                Text(cat.bar).font(.footnote).foregroundStyle(Palette.accent)
                                Text("\(cat.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                            }
                        }
                        ForEach(failures.items, id: \.reason) { item in
                            VStack(alignment: .leading, spacing: 1) {
                                Text(item.name).font(.footnote).foregroundStyle(Palette.text)
                                Text("\(item.reason) Â· \(item.age)").font(.footnote).foregroundStyle(Palette.tertiary)
                            }
                        }
                    }
                    let approvals = insights.approvals
                    Text(approvals.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(approvals.bar).font(.footnote).foregroundStyle(Palette.accent)
                    ForEach(approvals.items, id: \.id) { item in
                        VStack(alignment: .leading, spacing: 1) {
                            Text(item.title).font(.footnote).foregroundStyle(Palette.text)
                            Text("\(item.detail) Â· \(item.age)").font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let zones = insights.timezone
                    Text(zones.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text("\(L10n.tr("This computer")): \(zones.local)").font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(zones.all, id: \.name) { zone in
                        HStack(spacing: 6) {
                            Text(zone.label).font(.footnote).foregroundStyle(Palette.secondary)
                            Text(zone.bar).font(.footnote).foregroundStyle(Palette.accent)
                            Text("\(zone.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let digest = insights.digest
                    Text(digest.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(digest.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    Text(digest.oneLine).font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(digest.stats, id: \.id) { item in
                        HStack(spacing: 6) {
                            Text(item.label).font(.footnote).foregroundStyle(Palette.secondary)
                            Text(item.value).font(.footnote).foregroundStyle(Palette.accent)
                        }
                    }
                    let advice = insights.advice
                    Text(advice.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(advice.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(advice.items, id: \.id) { item in
                        VStack(alignment: .leading, spacing: 1) {
                            Text("\(item.priorityLabel): \(item.title)").font(.footnote).foregroundStyle(Palette.secondary)
                            Text(item.detail).font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let session = insights.session
                    Text(session.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(session.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    Text(session.bar).font(.footnote).foregroundStyle(Palette.accent)
                    ForEach(session.lines, id: \.id) { item in
                        Text("\(item.ok ? "â—" : "â—‹") \(item.label): \(item.detail)")
                            .font(.footnote).foregroundStyle(item.ok ? Palette.text : Palette.secondary)
                    }
                    let workspace = insights.workspace
                    Text(workspace.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(workspace.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(workspace.lines, id: \.id) { item in
                        Text("\(item.set ? "â—" : "â—‹") \(item.label): \(item.detail)")
                            .font(.footnote).foregroundStyle(item.set ? Palette.text : Palette.secondary)
                    }
                    let memory = insights.memory
                    Text(memory.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(memory.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Shared notes")): \(memory.shared)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text(memory.sharedDetail).font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(memory.lines, id: \.id) { item in
                        Text("\(item.on ? "â—" : "â—‹") \(item.title): \(item.detail)")
                            .font(.footnote).foregroundStyle(item.on ? Palette.text : Palette.secondary)
                    }
                    let tuning = insights.tuning
                    Text(tuning.effort).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(tuning.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(tuning.options, id: \.key) { opt in
                        Text("\(opt.title): \(opt.value)").font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    let accounts = insights.connectors
                    Text(accounts.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    ForEach(accounts.categories, id: \.kind) { cat in
                        HStack(spacing: 6) {
                            Text(cat.kind).font(.footnote).foregroundStyle(Palette.secondary)
                            Text(cat.bar).font(.footnote).foregroundStyle(Palette.accent)
                            Text("\(cat.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    ForEach(accounts.connectors, id: \.name) { item in
                        VStack(alignment: .leading, spacing: 1) {
                            Text(item.name).font(.footnote).foregroundStyle(Palette.text)
                            Text(item.detail).font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let identity = insights.identity
                    Text(identity.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    HStack(spacing: 12) {
                        Text("\(L10n.tr("Roster")): \(identity.band)")
                        Text("\(L10n.tr("Section")): \(identity.section)")
                        Text("\(L10n.tr("Rank")): \(identity.rank)")
                    }
                    .font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(identity.color) Â· \(identity.shape) Â· \(identity.look)")
                        .font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(identity.traits, id: \.id) { trait in
                        Text("\(trait.on ? "â—" : "â—‹") \(trait.label): \(trait.detail)")
                            .font(.footnote).foregroundStyle(trait.on ? Palette.text : Palette.secondary)
                    }
                    let resilience = insights.resilience
                    Text(resilience.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(resilience.bar).font(.footnote).foregroundStyle(Palette.accent)
                    Text(resilience.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    Text(resilience.switches.map { "\($0.on ? "â—" : "â—‹") \($0.label)" }.joined(separator: "  "))
                        .font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(resilience.fallbacks, id: \.backend) { fb in
                        Text(fb.label).font(.footnote).foregroundStyle(Palette.text)
                    }
                    let trust = insights.trust
                    Text(trust.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(trust.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    Text("\(L10n.tr("Approval")): \(trust.modeLabel)").font(.footnote).foregroundStyle(Palette.secondary)
                    Text(trust.modeDetail).font(.footnote).foregroundStyle(Palette.tertiary)
                    ForEach(trust.rules, id: \.pattern) { rule in
                        VStack(alignment: .leading, spacing: 1) {
                            Text("\(rule.decision): \(rule.pattern)").font(.footnote).foregroundStyle(Palette.text)
                            if !rule.kind.isEmpty { Text(rule.kind).font(.footnote).foregroundStyle(Palette.tertiary) }
                        }
                    }
                    let library = insights.library
                    Text(library.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    ForEach(library.kinds, id: \.kind) { kind in
                        HStack(spacing: 6) {
                            Text(kind.kind).font(.footnote).foregroundStyle(Palette.secondary)
                            Text(kind.bar).font(.footnote).foregroundStyle(Palette.accent)
                            Text("\(kind.count)").font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    ForEach(library.skills.prefix(8), id: \.name) { skill in
                        VStack(alignment: .leading, spacing: 1) {
                            Text(skill.name).font(.footnote).foregroundStyle(Palette.text)
                            Text(skill.detail).font(.footnote).foregroundStyle(Palette.tertiary)
                        }
                    }
                    let schedule = insights.routineSummary
                    Text(schedule.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(schedule.bar).font(.footnote).foregroundStyle(Palette.accent)
                    HStack(spacing: 12) {
                        Text("\(L10n.tr("Active")): \(schedule.active)")
                        Text("\(L10n.tr("Paused")): \(schedule.paused)")
                        Text(schedule.mix)
                    }
                    .font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(schedule.soonest, id: \.id) { item in
                        HStack(spacing: 6) {
                            Text(item.enabled ? "â—" : "â—‹").foregroundStyle(Palette.secondary)
                            Text("\(item.name) Â· \(item.trigger)").font(.footnote).foregroundStyle(Palette.text)
                            if !item.nextIn.isEmpty {
                                Text(item.nextIn).font(.footnote).foregroundStyle(Palette.tertiary)
                            }
                        }
                    }
                    let week = insights.week
                    Text(week.verdict).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(week.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    HStack(spacing: 12) {
                        Text("\(L10n.tr("Steps")): \(week.totalLabel)")
                        Text("\(L10n.tr("Trend")): \(week.trend.label)")
                    }
                    .font(.footnote).foregroundStyle(Palette.secondary)
                    if let peak = week.peak {
                        Text("\(L10n.tr("Busiest")): \(peak.label) Â· \(peak.count)")
                            .font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    ForEach(week.top, id: \.label) { day in
                        HStack(spacing: 6) {
                            Text(day.label).font(.footnote).foregroundStyle(Palette.tertiary)
                            Text(day.bar).font(.footnote).foregroundStyle(Palette.accent)
                            Text("\(day.count)").font(.footnote).foregroundStyle(Palette.secondary)
                        }
                    }
                    let profile = insights.profile
                    Text(profile.bar).font(.footnote).foregroundStyle(Palette.accent)
                    Text(profile.headline).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    if !profile.nextUp.isEmpty {
                        Text("\(L10n.tr("Next up")): \(profile.nextUp.map(\.title).joined(separator: " Â· "))")
                            .font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    ForEach(profile.caps) { cap in
                        Text("\(cap.enabled ? "â—" : "â—‹") \(cap.title): \(cap.detail)")
                            .font(.footnote)
                            .foregroundStyle(cap.enabled ? Palette.text : Palette.secondary)
                    }
                    let health = insights.health
                    Text(health.label).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                    Text(health.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    ForEach(health.checks) { item in
                        Text("\(item.title): \(item.detail)")
                            .font(.footnote)
                            .foregroundStyle(item.severity == "error" ? Palette.danger : Palette.secondary)
                    }
                    let activity = insights.activity
                    Text(activity.headline).font(.footnote).foregroundStyle(Palette.secondary)
                    HStack(spacing: 12) {
                        Text("\(L10n.tr("Steps")): \(activity.steps)")
                        if activity.errors > 0 {
                            Text("\(activity.errors) \(L10n.tr("failed"))").foregroundStyle(Palette.danger)
                        }
                    }
                    .font(.footnote)
                    .foregroundStyle(Palette.secondary)
                    if !activity.groups.isEmpty {
                        Text(activity.groups.prefix(6).map { "\($0.count) \($0.label)" }.joined(separator: " Â· "))
                            .font(.footnote).foregroundStyle(Palette.secondary)
                    }
                    if !activity.days.isEmpty {
                        ForEach(activity.days.suffix(5)) { day in
                            HStack(spacing: 6) {
                                Text(day.label).font(.footnote).foregroundStyle(Palette.tertiary)
                                Text(String(repeating: "â–®", count: max(1, day.width)))
                                    .font(.footnote).foregroundStyle(Palette.accent)
                                Text("\(day.count)").font(.footnote).foregroundStyle(Palette.secondary)
                            }
                        }
                    }
                    ForEach(activity.items.prefix(6), id: \.text) { step in
                        VStack(alignment: .leading, spacing: 1) {
                            Text(step.text)
                                .font(.footnote)
                                .foregroundStyle(step.status == "error" ? Palette.danger : Palette.text)
                            if !step.detail.isEmpty {
                                Text(step.detail).font(.footnote).foregroundStyle(Palette.tertiary)
                            }
                        }
                    }
                    if !insights.recentWork.isEmpty {
                        Text(L10n.tr("Recent work")).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                        ForEach(insights.recentWork, id: \.self) { line in
                            Text(line).font(.footnote).foregroundStyle(Palette.secondary)
                        }
                    }
                    if insights.routines.isEmpty {
                        Text(L10n.tr("No routines yet.")).font(.footnote).foregroundStyle(Palette.tertiary)
                    } else {
                        ForEach(insights.routines) { routine in
                            VStack(alignment: .leading, spacing: 2) {
                                HStack(spacing: 6) {
                                    Text(routine.name).font(.subheadline.weight(.semibold)).foregroundStyle(Palette.text)
                                    if !routine.enabled {
                                        Text(L10n.tr("Paused")).font(.footnote).foregroundStyle(Palette.secondary)
                                    }
                                }
                                if !routine.schedules.isEmpty {
                                    Text(routine.schedules.joined(separator: " Â· "))
                                        .font(.footnote).foregroundStyle(Palette.secondary)
                                }
                                if let next = routine.nextIn {
                                    Text(L10n.tr("Next in {time}").replacingOccurrences(of: "{time}", with: next))
                                        .font(.footnote).foregroundStyle(Palette.tertiary)
                                }
                            }
                        }
                    }
                }
            } else {
                Text(L10n.tr("Loadingâ€¦")).font(.footnote).foregroundStyle(Palette.secondary)
            }
        }
        .task(id: botId) { await load() }
    }

    private func load() async {
        insights = nil
        failed = false
        guard let client = model.client else { return }
        do {
            insights = try await client.call("botInsights", ["botId": botId])
        } catch {
            failed = true
        }
    }
}
