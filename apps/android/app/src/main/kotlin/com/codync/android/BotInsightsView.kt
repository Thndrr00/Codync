package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import com.codync.android.core.BotInsights
import com.codync.android.design.*

/** A bot's routines, model and daily use, read from the host's `botInsights` method. */
@Composable internal fun BotInsightsView(botId: String, state: AppState, store: AppStore) {
    var data by remember(botId) { mutableStateOf<BotInsights?>(null) }
    var error by remember(botId) { mutableStateOf<String?>(null) }
    LaunchedEffect(botId, state.generation) {
        data = null
        error = null
        try { data = store.botInsights(botId) } catch (e: Exception) { error = e.message }
    }
    CardForm {
        if (error != null) CardSection("Insights") {
            row { Text("Could not load insights.", style = Type.body, color = Palette.secondary) }
        } else if (data == null) CardSection("Insights") {
            row { Text("LoadingÃƒÂ¢Ã¢â€šÂ¬Ã‚Â¦", style = Type.body, color = Palette.secondary) }
        } else {
            val insights = data!!
            if (insights.description.isNotBlank()) CardSection("About") {
                row { Text(insights.description, style = Type.caption, color = Palette.secondary) }
            }
            insights.provider?.let { provider ->
                CardSection("Model") { row { ValueRow("Agent", provider) } }
            }
            CardSection("Today") {
                row {
                    ValueRow("Tokens", if (insights.usage.limit != null) "${insights.usage.usedText} / ${insights.usage.limit}" else insights.usage.usedText)
                }
                row { ValueRow("Skills", insights.skills.total.toString()) }
            }
            val inputsteps = insights.inputsteps
            CardSection("Input steps") {
                row { Text(inputsteps.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Steps", inputsteps.steps.toString()) }
                row { ValueRow("Typed", inputsteps.typed) }
                row { ValueRow("Clicks", inputsteps.count.toString()) }
            }
            val mcpremote = insights.mcpremote
            CardSection("Remote MCP") {
                row { Text(mcpremote.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Servers", mcpremote.servers.toString()) }
                row { ValueRow("Tools", mcpremote.tools.toString()) }
                row { ValueRow("Signed in", mcpremote.signedIn.toString()) }
                row { ValueRow("Secure", if (mcpremote.secure) "Yes" else "No") }
            }
            val composio = insights.composio
            CardSection("Composio") {
                row { Text(composio.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Signed in", if (composio.signedIn) "Yes" else "No") }
                row { ValueRow("Tools", composio.tools.toString()) }
                row { ValueRow("Answer", if (composio.failed) "Error" else composio.text) }
            }
            val computerrules = insights.computerrules
            CardSection("Computer use") {
                row { Text(computerrules.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Window actions", computerrules.actions.toString()) }
                row { ValueRow("Browsers", computerrules.browsers.toString()) }
                row { ValueRow("App", computerrules.app) }
                row { ValueRow("Last step", computerrules.line) }
            }
            val storage = insights.storage
            CardSection("Storage") {
                row { Text(storage.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Freed", storage.freed) }
                row { ValueRow("Old files", storage.stale.toString()) }
                row { ValueRow("Sweep", storage.sweep) }
                row { ValueRow("Cleaned", storage.cleaned) }
            }
            val groups = insights.groups
            CardSection("Group room") {
                row { Text(groups.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Members", groups.members.toString()) }
                row { ValueRow("Lead", groups.lead) }
                row { ValueRow("Mentions", groups.mentions.toString()) }
                row { ValueRow("Paused", if (groups.paused) "Yes" else "No") }
            }
            val focusedwindow = insights.focusedwindow
            CardSection("Window in front") {
                row { Text(focusedwindow.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("App", focusedwindow.app.ifEmpty { "-" }) }
                row { ValueRow("Title", focusedwindow.title.ifEmpty { "-" }) }
                row { ValueRow("Own window", if (focusedwindow.own) "Yes" else "No") }
            }
            val agentupdates = insights.agentupdates
            CardSection("Agent updates") {
                row { Text(agentupdates.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Current", agentupdates.current) }
                row { ValueRow("Latest", agentupdates.latest) }
                row { ValueRow("Installed via", agentupdates.kind) }
                row { ValueRow("Updates with", agentupdates.via) }
            }
            val directapps = insights.directapps
            CardSection("App servers") {
                row { Text(directapps.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Apps", directapps.apps.toString()) }
                row { ValueRow("No sign-in", directapps.open.toString()) }
                row { ValueRow("Best tool", directapps.best.ifEmpty { "-" }) }
            }
            val pairgrants = insights.pairgrants
            CardSection("Pairing grants") {
                row { Text(pairgrants.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kept", "${pairgrants.kept} / ${pairgrants.cap}") }
                row { ValueRow("Full", "${pairgrants.full}%") }
                row { ValueRow("Next to run out", pairgrants.soonest.ifEmpty { "-" }) }
                row { ValueRow("Left", pairgrants.left) }
            }
            val outsideapi = insights.outsideapi
            CardSection("Outside API") {
                row { Text(outsideapi.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", outsideapi.keys.toString()) }
                row { ValueRow("Hint", outsideapi.hint.ifEmpty { "-" }) }
                row { ValueRow("MCP", if (outsideapi.mcp) "On" else "Off") }
                row { ValueRow("Address", outsideapi.url) }
            }
            val linkedcomputer = insights.linkedcomputer
            CardSection("Linked computer") {
                row { Text(linkedcomputer.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Linked", if (linkedcomputer.linked) "Yes" else "No") }
                row { ValueRow("Computer", linkedcomputer.name.ifEmpty { "-" }) }
                row { ValueRow("Allowed", linkedcomputer.allowed.toString()) }
                row { ValueRow("Largest", "${linkedcomputer.max / 1048576} MB") }
            }
            val screencontrol = insights.screencontrol
            CardSection("Screen control") {
                row { Text(screencontrol.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Held", if (screencontrol.held) "Yes" else "No") }
                row { ValueRow("Mine", if (screencontrol.mine) "Yes" else "No") }
                row { ValueRow("Via", screencontrol.via) }
                row { ValueRow("Idle limit", "${screencontrol.idle / 1000} s") }
            }
            val windowrows = insights.windowrows
            CardSection("Window rows") {
                row { Text(windowrows.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", windowrows.rows.toString()) }
                row { ValueRow("Known", windowrows.known.toString()) }
                row { ValueRow("Changes", windowrows.changes.toString()) }
                row { ValueRow("First line", windowrows.line.ifEmpty { "-" }) }
            }
            val memoryembed = insights.memoryembed
            CardSection("Memory vectors") {
                row { Text(memoryembed.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Dimensions", memoryembed.dims.toString()) }
                row { ValueRow("Tokens", memoryembed.tokens.toString()) }
                row { ValueRow("Alike", "${memoryembed.similarity}%") }
                row { ValueRow("Kind", memoryembed.kind) }
            }
            val modelcatalog = insights.modelcatalog
            CardSection("Model catalog") {
                row { Text(modelcatalog.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Models", modelcatalog.models.toString()) }
                row { ValueRow("Default", modelcatalog.defaultModel ?: "-") }
                row { ValueRow("Route", modelcatalog.route) }
                row { ValueRow("Read", modelcatalog.line) }
            }
            val globaldefaults = insights.globaldefaults
            CardSection("Global defaults") {
                row { Text(globaldefaults.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Follows", globaldefaults.line) }
                row { ValueRow("Fields", globaldefaults.fields.toString()) }
                row { ValueRow("Kept", globaldefaults.kept.toString()) }
                row { ValueRow("Own now", globaldefaults.dropped.toString()) }
            }
            val dictationflow = insights.dictationflow
            CardSection("Dictation flow") {
                row { Text(dictationflow.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Words", dictationflow.words.toString()) }
                row { ValueRow("Rate", "${dictationflow.rate} wpm") }
                row { ValueRow("Streak", "${dictationflow.streak} d") }
                row { ValueRow("Snippets", dictationflow.snippets.toString()) }
            }
            val voicefollow = insights.voicefollow
            CardSection("Voice follow-ups") {
                row { Text(voicefollow.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Last", voicefollow.last.ifEmpty { "-" }) }
                row { ValueRow("Undo", voicefollow.reversible ?: "-") }
                row { ValueRow("Repeat", voicefollow.repeat ?: "-") }
                row { ValueRow("Targets", voicefollow.targets.toString()) }
            }
            val releasepick = insights.releasepick
            CardSection("App release") {
                row { Text(releasepick.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Running", releasepick.current) }
                row { ValueRow("Newest", releasepick.version) }
                row { ValueRow("Replaces itself", if (releasepick.canReplace) "Yes" else "No") }
                row { ValueRow("From GitHub", if (releasepick.host) "Yes" else "No") }
            }
            val focusclock = insights.focusclock
            CardSection("Focus clock") {
                row { Text(focusclock.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", focusclock.phase) }
                row { ValueRow("Left", focusclock.clock) }
                row { ValueRow("Work", "${focusclock.work} min") }
                row { ValueRow("Rest", "${focusclock.rest} min") }
            }
            val dictationkeys = insights.dictationkeys
            CardSection("Dictation key") {
                row { Text(dictationkeys.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", dictationkeys.phase) }
                row { ValueRow("Hold", "%.2f s".format(dictationkeys.hold)) }
                row { ValueRow("Double tap", "%.2f s".format(dictationkeys.doubleTap)) }
                row { ValueRow("Shortcut", dictationkeys.problem) }
            }
            val pillsessions = insights.pillsessions
            CardSection("Card sessions") {
                row { Text(pillsessions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Live", pillsessions.live.toString()) }
                row { ValueRow("Working", pillsessions.working.toString()) }
                row { ValueRow("Owner", pillsessions.owner ?: "-") }
                row { ValueRow("Scope", pillsessions.scope) }
            }
            val dictationstats = insights.dictationstats
            CardSection("Dictation stats") {
                row { Text(dictationstats.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Period", dictationstats.label) }
                row { ValueRow("Words", dictationstats.wordsText) }
                row { ValueRow("Dictations", dictationstats.dictations.toString()) }
                row { ValueRow("Saved", dictationstats.saved) }
                row { ValueRow("Top app", dictationstats.topApp ?: "-") }
            }
            val dictationlanes = insights.dictationlanes
            CardSection("Dictation languages") {
                row { Text(dictationlanes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Listening", dictationlanes.lanes.toString()) }
                row { ValueRow("Best", dictationlanes.best ?: "-") }
                row { ValueRow("Sure", "${Math.round(dictationlanes.confidence * 100)}%") }
                row { ValueRow("Automatic", dictationlanes.automatic.toString()) }
            }
            val echofilter = insights.echofilter
            CardSection("Echo filter") {
                row { Text(echofilter.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kept", echofilter.kept.toString()) }
                row { ValueRow("From speakers", echofilter.removed.toString()) }
                row { ValueRow("Lag", echofilter.lag?.let { "$it frames" } ?: "-") }
                row { ValueRow("Echo gain", echofilter.gain?.let { "%.2f".format(it) } ?: "-") }
            }
            val mailtriage = insights.mailtriage
            CardSection("Mail triage") {
                row { Text(mailtriage.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Action", mailtriage.action ?: "-") }
                row { ValueRow("Reason", mailtriage.reason ?: "-") }
                row { ValueRow("VIP", mailtriage.vip ?: "-") }
                row { ValueRow("Banned", mailtriage.banned ?: "-") }
            }
            val islandplacement = insights.islandplacement
            CardSection("Island corner") {
                row { Text(islandplacement.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Placement", islandplacement.placement) }
                row { ValueRow("Corner", if (islandplacement.corner) "Yes" else "No") }
                row { ValueRow("Pills", islandplacement.pills.toString()) }
                row { ValueRow("Snap", islandplacement.snap ?: "-") }
            }
            val focusdisplay = insights.focusdisplay
            CardSection("Focus pill") {
                row { Text(focusdisplay.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pill", focusdisplay.pill) }
                row { ValueRow("Phase", focusdisplay.phase) }
                row { ValueRow("Elapsed", "${focusdisplay.percent}%") }
                row { ValueRow("Paused", if (focusdisplay.paused) "Yes" else "No") }
            }
            val voicepick = insights.voicepick
            CardSection("Voice") {
                row { Text(voicepick.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Voice", voicepick.voice ?: "-") }
                row { ValueRow("Gender", voicepick.gender ?: "-") }
                row { ValueRow("Quality", voicepick.quality) }
                row { ValueRow("Installed", voicepick.count.toString()) }
            }
            val linkadmission = insights.linkadmission
            CardSection("Link slots") {
                row { Text(linkadmission.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("In use", "${linkadmission.slots} / ${linkadmission.slots + linkadmission.free}") }
                row { ValueRow("Strangers", "${linkadmission.strangers} / 4") }
                row { ValueRow("Known", linkadmission.known) }
                row { ValueRow("Pressure", linkadmission.pressure) }
            }
            val linkprotocol = insights.linkprotocol
            CardSection("Pairing") {
                row { Text(linkprotocol.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Version", "v${linkprotocol.version}") }
                row { ValueRow("Port", linkprotocol.port.toString()) }
                row { ValueRow("Computer", linkprotocol.instance) }
                row { ValueRow("Shows as", linkprotocol.fingerprint ?: "-") }
            }
            val sessionboard = insights.sessionboard
            CardSection("Session board") {
                row { Text(sessionboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sessions", sessionboard.sessions.toString()) }
                row { ValueRow("Waiting", sessionboard.waiting.toString()) }
                row { ValueRow("Showing", sessionboard.shown ?: "-") }
                row { ValueRow("Places", sessionboard.places.joinToString(" · ")) }
            }
            val turnend = insights.turnend
            CardSection("Turn end") {
                row { Text(turnend.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Silence", turnend.label) }
                row { ValueRow("Open", if (turnend.extending) "Yes" else "No") }
                row { ValueRow("Words", turnend.words.toString()) }
                row { ValueRow("Ceiling", "${turnend.ceiling} ms") }
            }
            val wakephrase = insights.wakephrase
            CardSection("Wake phrase") {
                row { Text(wakephrase.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Command", wakephrase.command.ifEmpty { "-" }) }
                row { ValueRow("Matched", if (wakephrase.matched) "Yes" else "No") }
                row { ValueRow("Heard", wakephrase.repeats.toString()) }
                row { ValueRow("Starts at", wakephrase.start?.toString() ?: "-") }
            }
            val energyvad = insights.energyvad
            CardSection("Voice activity") {
                row { Text(energyvad.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", if (energyvad.active) "Listening" else "Quiet") }
                row { ValueRow("Level", energyvad.power) }
                row { ValueRow("Silence", "${energyvad.silenceMs} ms") }
                row { ValueRow("Ceiling", "${energyvad.activeLimit} frames") }
            }
            val transcriptlog = insights.transcriptlog
            CardSection("Transcripts") {
                row { Text(transcriptlog.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Newest", transcriptlog.newest ?: "-") }
                row { ValueRow("Went to", transcriptlog.label ?: "-") }
                row { ValueRow("Most common", transcriptlog.common ?: "-") }
                row { ValueRow("Heard", transcriptlog.age) }
            }
            val entityresolve = insights.entityresolve
            CardSection("Name matching") {
                row { Text(entityresolve.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Said", entityresolve.query) }
                row { ValueRow("Matched", entityresolve.id ?: "-") }
                row { ValueRow("By", entityresolve.aliasWord) }
                row { ValueRow("Near names", entityresolve.nearMatches.size.toString()) }
            }
            val voiceintents = insights.voiceintents
            CardSection("Voice commands") {
                row { Text(voiceintents.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kind", voiceintents.kind) }
                row { ValueRow("Complete", if (voiceintents.complete) "Yes" else "No") }
                row { ValueRow("Undo", voiceintents.inverse ?: "-") }
                row { ValueRow("Asks", voiceintents.question ?: "-") }
            }
            val captionbox = insights.captionbox
            CardSection("Caption") {
                row { Text(captionbox.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Heard", captionbox.heard.ifEmpty { "-" }) }
                row { ValueRow("Answer", "${captionbox.body} pt") }
                row { ValueRow("More", if (captionbox.more) "Yes" else "No") }
                row { ValueRow("Hides in", "${captionbox.hidesIn} ms") }
            }
            val questionqueue = insights.questionqueue
            CardSection("Waiting answers") {
                row { Text(questionqueue.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Waiting", "${questionqueue.count} / ${questionqueue.max}") }
                row { ValueRow("Question", questionqueue.head ?: "-") }
                row { ValueRow("On", questionqueue.pill ?: "-") }
                row { ValueRow("Timeout", "${questionqueue.timeout} ms") }
            }
            val approvalqueue = insights.approvalqueue
            CardSection("Permissions") {
                row { Text(approvalqueue.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Waiting", "${approvalqueue.count} / ${approvalqueue.max}") }
                row { ValueRow("Request", approvalqueue.head ?: "-") }
                row { ValueRow("On", approvalqueue.pill ?: "-") }
                row { ValueRow("Mixed", if (approvalqueue.mixed) "Yes" else "No") }
            }
            val shortcutspecs = insights.shortcutspecs
            CardSection("Shortcut keys") {
                row { Text(shortcutspecs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Open chat", shortcutspecs.display ?: "-") }
                row { ValueRow("Island", shortcutspecs.island ?: "-") }
                row { ValueRow("Enabled", "${shortcutspecs.enabled} / ${shortcutspecs.actionCount}") }
                row { ValueRow("Clashes", shortcutspecs.clashes.size.toString()) }
            }
            val workstreak = insights.workstreak
            CardSection("Work stretch") {
                row { Text(workstreak.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Mood", workstreak.mood) }
                row { ValueRow("Worked", workstreak.worked?.let { "${it / 60000} min" } ?: "-") }
                row { ValueRow("Break after", "${workstreak.breakGap / 60000} min") }
                row { ValueRow("Review", "${workstreak.moments} / ${workstreak.needed}") }
            }
            val claudehost = insights.claudehost
            CardSection("Session host") {
                row { Text(claudehost.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("App", claudehost.name) }
                row { ValueRow("Pill", claudehost.pill) }
                row { ValueRow("Hooks", claudehost.hookLine) }
                row { ValueRow("Terminals", claudehost.terminalNames.toString()) }
            }
            val launchscript = insights.launchscript
            CardSection("Session launch") {
                row { Text(launchscript.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Terminal", launchscript.terminal) }
                row { ValueRow("Way", launchscript.way) }
                row { ValueRow("Prompt", if (launchscript.hasPrompt) launchscript.prompt else "-") }
                row { ValueRow("Dropped", launchscript.dropped.toString()) }
            }
            val settingsfile = insights.settingsfile
            CardSection("Settings file") {
                row { Text(settingsfile.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("File", settingsfile.file) }
                row { ValueRow("Hooks", settingsfile.hooks.toString()) }
                row { ValueRow("Backup", settingsfile.backup) }
                row { ValueRow("Safe", if (settingsfile.safe) "Yes" else "No") }
            }
            val contributions = insights.contributions
            CardSection("Contributions") {
                row { Text(contributions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Active days", "${contributions.active} / ${contributions.days}") }
                row { ValueRow("Longest run", "${contributions.longestRun} d") }
                row { ValueRow("Busiest", contributions.busiest?.let { "${it.date} (${it.count})" } ?: "-") }
                row { ValueRow("Weeks", contributions.weeks.toString()) }
            }
            val pulseevents = insights.pulseevents
            CardSection("GitHub pulse") {
                row { Text(pulseevents.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("My PRs", pulseevents.mine.toString()) }
                row { ValueRow("To review", pulseevents.review.toString()) }
                row { ValueRow("Events", pulseevents.events.size.toString()) }
                row { ValueRow("Running", if (pulseevents.pending) "Yes" else "No") }
            }
            val phoneinstructions = insights.phoneinstructions
            CardSection("Phone instructions") {
                row { Text(phoneinstructions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Claude", phoneinstructions.executable ?: "not found") }
                row { ValueRow("Poll", "${phoneinstructions.poll / 1000} s") }
                row { ValueRow("Expires", "${phoneinstructions.maxAge} min") }
                row { ValueRow("Ready", if (phoneinstructions.canRun) "Yes" else "No") }
            }
            val notebuilder = insights.notebuilder
            CardSection("Call notes") {
                row { Text(notebuilder.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Lines", notebuilder.lines.toString()) }
                row { ValueRow("Mine", notebuilder.mine.toString()) }
                row { ValueRow("Others", notebuilder.others.toString()) }
                row { ValueRow("Pause", "${notebuilder.pauseSeconds} s") }
            }
            val stripebalance = insights.stripebalance
            CardSection("Payments") {
                row { Text(stripebalance.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Balance", stripebalance.primary ?: "-") }
                row { ValueRow("Currencies", stripebalance.currencies.toString()) }
                row { ValueRow("Charges", stripebalance.charges.toString()) }
                row { ValueRow("Key", stripebalance.secretKey) }
            }
            val nowplayingbar = insights.nowplayingbar
            CardSection("Now playing bar") {
                row { Text(nowplayingbar.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Elapsed", nowplayingbar.elapsed) }
                row { ValueRow("Left", nowplayingbar.left.ifEmpty { "-" }) }
                row { ValueRow("Volume", "${nowplayingbar.volume}%") }
                row { ValueRow("Seek", if (nowplayingbar.canSeek) "Yes" else "No") }
            }
            val clipboardpaste = insights.clipboardpaste
            CardSection("File drop") {
                row { Text(clipboardpaste.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Session", clipboardpaste.target ?: "-") }
                row { ValueRow("Outcome", clipboardpaste.outcome) }
                row { ValueRow("Files", clipboardpaste.files.toString()) }
                row { ValueRow("Restores", if (clipboardpaste.restores) "Yes" else "No") }
            }
            val inboxsweep = insights.inboxsweep
            CardSection("Inbox") {
                row { Text(inboxsweep.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Entries", inboxsweep.entries.toString()) }
                row { ValueRow("Removing", inboxsweep.removing.toString()) }
                row { ValueRow("Kept", inboxsweep.kept.toString()) }                row { ValueRow("Keeps", "${inboxsweep.keepDays} days") }
            }
            val cryptoquotes = insights.cryptoquotes
            CardSection("Crypto") {
                row { Text(cryptoquotes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                cryptoquotes.rows.take(2).forEach { coin ->
                    row { ValueRow(coin.symbol, "${coin.price} · ${coin.change}") }
                }
                row { ValueRow("Up", "${cryptoquotes.up} / ${cryptoquotes.coins}") }
            }
            val portfolio = insights.portfolio
            CardSection("Portfolio") {
                row { Text(portfolio.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Total", portfolio.total) }
                row { ValueRow("Holdings", portfolio.holdings.toString()) }
                row { ValueRow("Accounts", portfolio.exchanges.toString()) }
                row { ValueRow("Largest", portfolio.largest?.let { "${it.symbol} ${Math.round(it.share * 100)}%" } ?: "-") }
            }
            val spotlightindex = insights.spotlightindex
            CardSection("Spotlight") {
                row { Text(spotlightindex.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Records", spotlightindex.records.toString()) }
                row { ValueRow("Expired", spotlightindex.expired.toString()) }
                row { ValueRow("Keeps", "${spotlightindex.expiryDays} days") }
                row { ValueRow("On", if (spotlightindex.enabled) "Yes" else "No") }
            }
            val turnarchive = insights.turnarchive
            CardSection("Turn archive") {
                row { Text(turnarchive.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Today", turnarchive.turns.toString()) }
                row { ValueRow("Files", turnarchive.files.toString()) }
                row { ValueRow("Lines", turnarchive.lines) }
                row { ValueRow("Per session", turnarchive.kept.toString()) }
            }
            val agentbackdrop = insights.agentbackdrop
            CardSection("Glow") {
                row { Text(agentbackdrop.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Glow", agentbackdrop.glow) }
                row { ValueRow("Dull", if (agentbackdrop.dull) "Yes" else "No") }
                row { ValueRow("Points", agentbackdrop.points.size.toString()) }
                row { ValueRow("Frames", "${agentbackdrop.frameMs} ms") }
            }
            val servicedetail = insights.servicedetail
            CardSection("Service detail") {
                row { Text(servicedetail.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tone", "${servicedetail.toneName} · ${servicedetail.label}") }
                row { ValueRow("Sections", servicedetail.sections.toString()) }
                row { ValueRow("Ask first", servicedetail.confirmFirst.toString()) }
                row { ValueRow("Result", if (servicedetail.result == null) "-" else servicedetail.resultLine) }
            }
            val servicesnapshot = insights.servicesnapshot
            CardSection("Services") {
                row { Text(servicesnapshot.headline, style = Type.subheadline.semibold, color = Palette.text) }
                servicesnapshot.rows.take(2).forEach { service ->
                    row { ValueRow(service.pill.removePrefix("integration_"), service.line) }
                }
                row { ValueRow("Warnings", servicesnapshot.warnings.toString()) }
            }
            val phonenotify = insights.phonenotify
            CardSection("Phone alerts") {
                row { Text(phonenotify.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Quiet", if (phonenotify.quiet) "Yes" else "No") }
                row { ValueRow("Announced", phonenotify.announced.toString()) }
                row { ValueRow("Silent", phonenotify.silenced.toString()) }
                row { ValueRow("Fresh for", "${phonenotify.fresh} min") }
            }
            val liveactivity = insights.liveactivity
            CardSection("Live activity") {
                row { Text(liveactivity.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Shows", liveactivity.compact) }
                row { ValueRow("Steps", "${liveactivity.bar.count { it }} / ${liveactivity.bar.size}") }
                row { ValueRow("Tone", liveactivity.toneName) }
                row { ValueRow("Others", liveactivity.others.toString()) }
            }
            val notesummary = insights.notesummary
            CardSection("Call summary") {
                row { Text(notesummary.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Engine", notesummary.label) }
                row { ValueRow("Words", notesummary.words.toString()) }
                row { ValueRow("Parts", notesummary.parts.toString()) }
                row { ValueRow("Writes", if (notesummary.writes) "Yes" else "No") }
            }
            val notecorrect = insights.notecorrect
            CardSection("Transcript fix") {
                row { Text(notecorrect.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Fixed", "${notecorrect.fixed} / ${notecorrect.lines}") }
                row { ValueRow("Batches", notecorrect.batches.toString()) }
                row { ValueRow("Names", notecorrect.names.toString()) }
                row { ValueRow("Plausible", if (notecorrect.plausible) "Yes" else "No") }
            }
            val flowhistory = insights.flowhistory
            CardSection("Dictation history") {
                row { Text(flowhistory.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Today", "${flowhistory.today} · ${flowhistory.todayTitle}") }
                row { ValueRow("Days", flowhistory.days.toString()) }
                row { ValueRow("Words", flowhistory.words.toString()) }
                row { ValueRow("Yesterday", flowhistory.yesterdayTitle) }
            }
            val cleanup = insights.cleanup
            CardSection("Clean-up check") {
                row { Text(cleanup.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Believed", if (cleanup.believed) "Yes" else "No") }
                row { ValueRow("Growth", "%.2f×".format(cleanup.growth)) }
                row { ValueRow("Model", cleanup.model) }
                row { ValueRow("Timeout", "${cleanup.timeout}s") }
            }
            val insightbars = insights.insightbars
            CardSection("Daily chart") {
                row { Text(insightbars.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Days", insightbars.days.toString()) }
                row { ValueRow("Labels every", insightbars.labelEvery.toString()) }
                row { ValueRow("Quiet days", insightbars.quiet.toString()) }
                row { ValueRow("Apps", insightbars.appsLine) }
            }
            val flowsettings = insights.flowsettings
            CardSection("Dictation settings") {
                row { Text(flowsettings.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Engine", flowsettings.engine) }
                row { ValueRow("Style", flowsettings.style) }
                row { ValueRow("History", flowsettings.history) }
                row { ValueRow("Apps", flowsettings.styles) }
            }
            val dictionary = insights.dictionary
            CardSection("Dictionary") {
                row { Text(dictionary.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Words", dictionary.words.toString()) }
                row { ValueRow("Replacements", dictionary.replacements.toString()) }
                row { ValueRow("Snippets", dictionary.snippets.toString()) }
                row { ValueRow("Latest", dictionary.lastSnippet ?: dictionary.lastReplacement ?: "—") }
            }
            val mochitroupe = insights.mochitroupe
            CardSection("Mochi troupe") {
                row { Text(mochitroupe.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Walking", mochitroupe.roaming.toString()) }
                row { ValueRow("Walkers", mochitroupe.walkers.toString()) }
                row { ValueRow("Meeting", mochitroupe.line) }
                row { ValueRow("Speed", "${mochitroupe.speed.getOrNull(0) ?: 0.0}–${mochitroupe.speed.getOrNull(1) ?: 0.0}/s") }
            }
            val pillframe = insights.pillframe
            CardSection("Pill frame") {
                row { Text(pillframe.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", pillframe.phase) }
                row { ValueRow("Size", "${pillframe.width} × ${pillframe.height}") }
                row { ValueRow("Bars", pillframe.bars.toString()) }
                row { ValueRow("Announcement", pillframe.announcement ?: "—") }
            }
            val modeldownload = insights.modeldownload
            CardSection("Speech model") {
                row { Text(modeldownload.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", modeldownload.state) }
                row { ValueRow("Action", modeldownload.action) }
                row { ValueRow("Languages", modeldownload.languages.toString()) }
                row { ValueRow("Model", modeldownload.model) }
            }
            val flowlanguages = insights.flowlanguages
            CardSection("Translate to") {
                row { Text(flowlanguages.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Language", flowlanguages.chosen) }
                row { ValueRow("Languages", flowlanguages.languages.toString()) }
                row { ValueRow("Variants", flowlanguages.variants.toString()) }
                row { ValueRow("Family", flowlanguages.family ?: "—") }
            }
            val voicemail = insights.voicemail
            CardSection("Spoken mail") {
                row { Text(voicemail.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("To", voicemail.recipient.ifEmpty { "—" }) }
                row { ValueRow("Subject", voicemail.subject ?: "—") }
                row { ValueRow("File", voicemail.file ?: "—") }
                row { ValueRow("Folder", voicemail.folder ?: "—") }
            }
            val voicetopics = insights.voicetopics
            CardSection("Spoken question") {
                row { Text(voicetopics.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Topic", voicetopics.label) }
                row { ValueRow("Question", if (voicetopics.question) "Yes" else "No") }
                row { ValueRow("Action", if (voicetopics.action) "Yes" else "No") }
                row { ValueRow("Service", if (voicetopics.service) "Yes" else "No") }
            }
            val voiceanswer = insights.voiceanswer
            CardSection("Spoken answer") {
                row { Text(voiceanswer.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(voiceanswer.line, style = Type.footnote, color = Palette.secondary) }
                row { ValueRow("Service", voiceanswer.service) }
                row { ValueRow("Language", if (voiceanswer.french) "fr" else "en") }
                row { ValueRow("Sessions", voiceanswer.sessions.toString()) }
            }
            val voicesettings = insights.voicesettings
            CardSection("Voice settings") {
                row { Text(voicesettings.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Language", voicesettings.language) }
                row { ValueRow("Listens", voicesettings.listen) }
                row { ValueRow("Engine", voicesettings.engine) }
                row { ValueRow("Microphone", voicesettings.mic) }
            }
            val turnsnapshot = insights.turnsnapshot
            CardSection("Turn snapshot") {
                row { Text(turnsnapshot.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Prompt", turnsnapshot.prompt.ifEmpty { "—" }) }
                row { ValueRow("Files", "${turnsnapshot.files} (${turnsnapshot.new} new)") }
                row { ValueRow("Lines", "+${turnsnapshot.added} −${turnsnapshot.removed}") }
                row { ValueRow("Failed", turnsnapshot.failed.toString()) }
            }
            val voiceparse = insights.voiceparse
            CardSection("Spoken parse") {
                row { Text(voiceparse.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Cleaned", voiceparse.line.ifEmpty { "—" }) }
                row { ValueRow("Words", voiceparse.words.toString()) }
                row { ValueRow("Parts", voiceparse.parts.size.toString()) }
                row { ValueRow("Volume", voiceparse.volume?.toString() ?: "—") }
            }
            val voiceweb = insights.voiceweb
            CardSection("Web search") {
                row { Text(voiceweb.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Query", voiceweb.query ?: "—") }
                row { ValueRow("Question", if (voiceweb.question) "Yes" else "No") }
                row { ValueRow("Request", if (voiceweb.request) "Yes" else "No") }
                row { ValueRow("App", voiceweb.app ?: "—") }
            }
            val whatsappgateway = insights.whatsappgateway
            CardSection("WhatsApp gateway") {
                row { Text(whatsappgateway.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Gateway", whatsappgateway.name) }
                row { ValueRow("Verified", if (whatsappgateway.verified) "Yes" else "No") }
                row { ValueRow("Media", whatsappgateway.media ?: "—") }
                row { ValueRow("Chat", whatsappgateway.chat ?: "—") }
            }
            val whatsapprest = insights.whatsapprest
            CardSection("WhatsApp link") {
                row { Text(whatsapprest.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Device", whatsapprest.device ?: "—") }
                row { ValueRow("Link", whatsapprest.link ?: "—") }
                row { ValueRow("Version", whatsapprest.version ?: "—") }
                row { ValueRow("Zip", whatsapprest.zip ?: "—") }
            }
            val hubpages = insights.hubpages
            CardSection("Hub pages") {
                row { Text(hubpages.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Page", hubpages.title.ifEmpty { "—" }) }
                row { ValueRow("Group", hubpages.group.ifEmpty { "—" }) }
                row { ValueRow("Pages", hubpages.pages.size.toString()) }
                row { ValueRow("Next", hubpages.next.ifEmpty { "—" }) }
            }
            val phoneactions = insights.phoneactions
            CardSection("Phone tap") {
                row { Text(phoneactions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Decision", phoneactions.decision) }
                row { ValueRow("Unlock", if (phoneactions.unlock) "Yes" else "No") }
                row { ValueRow("Pill", phoneactions.pill.ifEmpty { "—" }) }
                row { ValueRow("Reply", phoneactions.reply ?: "—") }
            }
            val chatpull = insights.chatpull
            CardSection("Time pull") {
                row { Text(chatpull.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Reveal", "%.0f%%".format(chatpull.reveal * 100)) }
                row { ValueRow("Pull", "%.0f px".format(chatpull.pull)) }
                row { ValueRow("Settle", "${chatpull.settle} · %.0f ms".format(chatpull.ms)) }
                row { ValueRow("Pan", if (chatpull.pan) "Yes" else "No") }
            }
            val applinks = insights.applinks
            CardSection("App links") {
                row { Text(applinks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Opens", applinks.href ?: applinks.web ?: "—") }
                row { ValueRow("App", if (applinks.app) "Yes" else "No") }
                row { ValueRow("Sections", applinks.sections.toString()) }
                row { ValueRow("Chat", applinks.chat) }
            }
            val typescale = insights.typescale
            CardSection("Type scale") {
                row { Text(typescale.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Style", "${typescale.os} · ${typescale.style}") }
                row { ValueRow("Weight", typescale.weight ?: "—") }
                row { ValueRow("Variant", "${typescale.variant} · ${typescale.variantSize ?: "—"}") }
                row { ValueRow("Chrome max", "${typescale.chromeMax}×") }
            }
            val picturezoom = insights.picturezoom
            CardSection("Picture zoom") {
                row { Text(picturezoom.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Double tap", "%.2f×".format(picturezoom.doubleTap)) }
                row { ValueRow("Most", "%.1f×".format(picturezoom.max)) }
                row { ValueRow("Pan room", "%.0f × %.0f".format(picturezoom.roomX, picturezoom.roomY)) }
                row { ValueRow("Closes", if (picturezoom.closes) "Yes" else "No") }
            }
            val humancheck = insights.humancheck
            CardSection("Bot check") {
                row { Text(humancheck.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Event", humancheck.event ?: "—") }
                row { ValueRow("Stays", if (humancheck.stays) "Yes" else "No") }
                row { ValueRow("Broken", if (humancheck.broken) "Yes" else "No") }
                row { ValueRow("Actions", humancheck.actions.size.toString()) }
            }
            val messagereceipts = insights.messagereceipts
            CardSection("Message receipts") {
                row { Text(messagereceipts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Status", messagereceipts.status ?: "—") }
                row { ValueRow("Ticks", messagereceipts.ticks) }
                row { ValueRow("Seen", messagereceipts.seen.size.toString()) }
                row { ValueRow("Done", if (messagereceipts.done) "Yes" else "No") }
            }
            val chatlook = insights.chatlook
            CardSection("Chat look") {
                row { Text(chatlook.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Style", chatlook.style) }
                row { ValueRow("Tone", chatlook.chatTone) }
                row { ValueRow("Words", "%.0f / %.0f".format(chatlook.words, chatlook.lineHeight)) }
                row { ValueRow("Faces", if (chatlook.faces) "Yes" else "No") }
            }
            val wallpaper = insights.wallpaper
            CardSection("Wallpaper") {
                row { Text(wallpaper.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kind", wallpaper.label) }
                row { ValueRow("Color", wallpaper.color ?: "—") }
                row { ValueRow("Own", if (wallpaper.own) "Yes" else "No") }
                row { ValueRow("Hues", wallpaper.hues.size.toString()) }
            }
            val canvascamera = insights.canvascamera
            CardSection("Canvas camera") {
                row { Text(canvascamera.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Zoom", "%.2f×".format(canvascamera.zoom)) }
                row { ValueRow("View", "%.0f × %.0f".format(canvascamera.view.w, canvascamera.view.h)) }
                row { ValueRow("Dots", "%.0f px".format(canvascamera.dots)) }
                row { ValueRow("Max", "${canvascamera.maxZoom}×") }
            }
            val sheetcamera = insights.sheetcamera
            CardSection("Sheet camera") {
                row { Text(sheetcamera.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", sheetcamera.rows.toString()) }
                row { ValueRow("Cols", sheetcamera.cols.toString()) }
                row { ValueRow("Frozen", "%.0f × %.0f".format(sheetcamera.frozen.x, sheetcamera.frozen.y)) }
                row { ValueRow("Visible", "${sheetcamera.visible.r1}–${sheetcamera.visible.r2}") }
            }
            val serverplaces = insights.serverplaces
            CardSection("Servers") {
                row { Text(serverplaces.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Places", serverplaces.signedIn.size.toString()) }
                row { ValueRow("Host", serverplaces.host) }
                row { ValueRow("Prefix", serverplaces.prefix.ifEmpty { "—" }) }
                row { ValueRow("Slug", serverplaces.slug) }
            }
            val conversations = insights.conversations
            CardSection("Conversations") {
                row { Text(conversations.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Unread", conversations.unread.toString()) }
                row { ValueRow("Threads", conversations.threads.toString()) }
                row { ValueRow("Waiting", conversations.waiting.toString()) }
                row { ValueRow("On top", conversations.favoritesFirst ?: "—") }
                row { ValueRow("Mission", conversations.mission ?: "—") }
            }
            val skyfield = insights.skyfield
            CardSection("Sky field") {
                row { Text(skyfield.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tone", skyfield.webTone.toString()) }
                row { ValueRow("Sky", "%.2f".format(skyfield.sky)) }
                row { ValueRow("Sprites", skyfield.sprites.toString()) }
                row { ValueRow("Grid", "%.0f × %.0f".format(skyfield.grid.w, skyfield.grid.h)) }
            }
            val canvasboard = insights.canvasboard
            CardSection("Canvas board") {
                row { Text(canvasboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Points", (canvasboard.stroke.points.size / 2).toString()) }
                row { ValueRow("Pen", "${canvasboard.pen.color} · %.0f".format(canvasboard.pen.width)) }
                row { ValueRow("Pending", canvasboard.pending) }
                row { ValueRow("Crop", "%.0f × %.0f".format(canvasboard.cropped.w, canvasboard.cropped.h)) }
            }
            val livetalk = insights.livetalk
            CardSection("Live talk") {
                row { Text(livetalk.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pins", "${livetalk.pins} · ${livetalk.open} open") }
                row { ValueRow("Agent", livetalk.agent ?: "—") }
                row { ValueRow("Draft", livetalk.draft?.let { "#${it.n}" } ?: "—") }
                row { ValueRow("Quote", livetalk.quote.time?.let { "$it s" } ?: livetalk.quote.label) }
            }
            val fileview = insights.fileview
            CardSection("File cards") {
                row { Text(fileview.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Type", "${fileview.picture.type} · ${fileview.picture.ext}") }
                row { ValueRow("Video", fileview.clock) }
                row { ValueRow("Tile", "${fileview.tile.width} px") }
                row { ValueRow("PDF", if (fileview.pdf.previewable) "Preview" else "—") }
            }
            val slidedeck = insights.slidedeck
            CardSection("Slide deck") {
                row { Text(slidedeck.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Scale", "%.2f".format(slidedeck.scale)) }
                row { ValueRow("Slide", "%.0f pt".format(slidedeck.height)) }
                row { ValueRow("Paragraphs", slidedeck.paragraphs.size.toString()) }
                row { ValueRow("Starts", "#${slidedeck.start + 1}") }
            }
            val calendarpager = insights.calendarpager
            CardSection("Calendar pager") {
                row { Text(calendarpager.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Today", calendarpager.today) }
                row { ValueRow("Week", calendarpager.weekStart) }
                row { ValueRow("Month", calendarpager.monthStart) }
                row { ValueRow("Grid", "${calendarpager.weeks.size} weeks") }
            }
            val connectorgallery = insights.connectorgallery
            CardSection("Connector gallery") {
                row { Text(connectorgallery.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Suggested", connectorgallery.suggestions.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Tiles", connectorgallery.tiles.size.toString()) }
                row { ValueRow("Sign in", connectorgallery.how.slack) }
                row { ValueRow("Monogram", connectorgallery.monogram) }
            }
            val vaultshelf = insights.vaultshelf
            CardSection("Vault shelf") {
                row { Text(vaultshelf.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tab", vaultshelf.tab) }
                row { ValueRow("Listed", vaultshelf.listed.toString()) }
                row { ValueRow("Key name", vaultshelf.keyName.ifEmpty { "—" }) }
                row { ValueRow("Website", vaultshelf.website ?: "—") }
            }
            val routineboard = insights.routineboard
            CardSection("Routine board") {
                row { Text(routineboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Live", routineboard.counts.active.toString()) }
                row { ValueRow("Paused", routineboard.counts.paused.toString()) }
                row { ValueRow("Next", routineboard.next.kind) }
                row { ValueRow("Runs", routineboard.caption.kind) }
            }
            val settingsboard = insights.settingsboard
            CardSection("Settings board") {
                row { Text(settingsboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sections", settingsboard.count.toString()) }
                row { ValueRow("Groups", settingsboard.groupsCount.toString()) }
                row { ValueRow("Personal", settingsboard.personal.main.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Advanced", settingsboard.personal.advanced.joinToString(", ").ifEmpty { "—" }) }
            }
            val chatrows = insights.chatrows
            CardSection("Chat rows") {
                row { Text(chatrows.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Words", "%.0f / %.0f".format(chatrows.text.name.getOrElse(0) { 0.0 }, chatrows.text.name.getOrElse(1) { 0.0 })) }
                row { ValueRow("Reactions", chatrows.pills.size.toString()) }
                row { ValueRow("Pins", chatrows.pins.size.toString()) }
                row { ValueRow("Title", chatrows.title.ifEmpty { "—" }) }
            }
            val yousky = insights.yousky
            CardSection("You sky") {
                row { Text(yousky.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Reach", "%.0f".format(yousky.reach)) }
                row { ValueRow("Density", "%.2f".format(yousky.pulling.dens)) }
                row { ValueRow("Armed", if (yousky.armed.at) "Yes" else "No") }
                row { ValueRow("Mark", "%.0f cells".format(yousky.geometry.cells)) }
            }
            val dashboardboard = insights.dashboardboard
            CardSection("Dashboard board") {
                row { Text(dashboardboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", dashboardboard.rowSizes.joinToString(" · ")) }
                row { ValueRow("Numbers", dashboardboard.numbers.joinToString(", ")) }
                row { ValueRow("Phase", dashboardboard.phase) }
                row { ValueRow("Action", dashboardboard.action) }
            }
            val videocontrols = insights.videocontrols
            CardSection("Video controls") {
                row { Text(videocontrols.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Clock", videocontrols.time) }
                row { ValueRow("Track", "%.2f".format(videocontrols.track.half)) }
                row { ValueRow("Rest", if (videocontrols.rest) "Yes" else "No") }
                row { ValueRow("Step", "%.0fs".format(videocontrols.stepSize)) }
            }
            val issueboard = insights.issueboard
            CardSection("Issue board") {
                row { Text(issueboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sections", issueboard.sections.size.toString()) }
                row { ValueRow("Tasks", issueboard.tasks.sumOf { it.items }.toString()) }
                row { ValueRow("Title", issueboard.title) }
                row { ValueRow("Late", if (issueboard.late) "Yes" else "No") }
            }
            val voicegesture = insights.voicegesture
            CardSection("Voice gesture") {
                row { Text(voicegesture.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Columns", voicegesture.played.count.toString()) }
                row { ValueRow("Level", "%.2f".format(voicegesture.levels.loud)) }
                row { ValueRow("Retry", "${voicegesture.retry.firstOrNull() ?: 0}ms") }
                row { ValueRow("Verdict", voicegesture.verdict.ok) }
            }
            val codesessions = insights.codesessions
            CardSection("Code sessions") {
                row { Text(codesessions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Repos", codesessions.groups.joinToString(", ") { it.repo }) }
                row { ValueRow("Branch", codesessions.branch) }
                row { ValueRow("Stats", codesessions.stats.words ?: "—") }
                row { ValueRow("Files", codesessions.folders.top.files.size.toString()) }
            }
            val screenviewport = insights.screenviewport
            CardSection("Screen viewport") {
                row { Text(screenviewport.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Fit", "%.2f".format(screenviewport.fit)) }
                row { ValueRow("Control", "%.2f".format(screenviewport.control)) }
                row { ValueRow("Desktop", "%.0f × %.0f".format(screenviewport.desk.w, screenviewport.desk.h)) }
                row { ValueRow("Tap", screenviewport.press.act ?: "—") }
            }
            val memberinvites = insights.memberinvites
            CardSection("Member invites") {
                row { Text(memberinvites.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pending", memberinvites.pending.toString()) }
                row { ValueRow("Inviters", memberinvites.inviters.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Addresses", memberinvites.addresses.size.toString()) }
                row { ValueRow("Link", memberinvites.link ?: "—") }
            }
            val dockplaces = insights.dockplaces
            CardSection("Dock places") {
                row { Text(dockplaces.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tabs", dockplaces.dock.joinToString(", ")) }
                row { ValueRow("Menu", dockplaces.menu.joinToString(", ")) }
                row { ValueRow("Sheets", dockplaces.sheets.size.toString()) }
                row { ValueRow("Place", dockplaces.places.here.kind) }
            }
            val reminders = insights.reminders
            CardSection("Reminders") {
                row { Text(reminders.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Quick times", reminders.presets.joinToString(", ") { it.preset }.ifEmpty { "—" }) }
                row { ValueRow("Clock", reminders.clock) }
                row { ValueRow("Stepper", "%02d:%02d".format(reminders.step.hour, reminders.step.minute)) }
                row { ValueRow("ISO", reminders.iso) }
            }
            val wiki = insights.wiki
            CardSection("Wiki") {
                row { Text(wiki.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pinned", wiki.home.pinned.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Folders", wiki.folders.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Pages", wiki.count.toString()) }
                row { ValueRow("Continue", wiki.continueWith.joinToString(", ").ifEmpty { "—" }) }
            }
            val constellation = insights.constellation
            CardSection("Constellation") {
                row { Text(constellation.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Most linked", constellation.mostLinked ?: "—") }
                row { ValueRow("Memory stars", constellation.memory.stars.size.toString()) }
                row { ValueRow("Wiki stars", constellation.wiki.stars.size.toString()) }
                row { ValueRow("Strongest", "${constellation.strongest.stars} ★ · ${constellation.strongest.links} links") }
            }
            val accountform = insights.accountform
            CardSection("Your account") {
                row { Text(accountform.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Handle", "@${accountform.handles.normalized}") }
                row { ValueRow("Name", accountform.changes.name ?: "—") }
                row { ValueRow("Timezone", accountform.changes.timezone ?: "—") }
                row { ValueRow("Issues", accountform.issues.toString()) }
            }
            val colorpick = insights.colorpick
            CardSection("Color picker") {
                row { Text(colorpick.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Red", "${colorpick.colors.red.hex} → ${colorpick.tiles.red.top}") }
                row { ValueRow("Blue", "${colorpick.colors.blue.hex} → ${colorpick.tiles.blue.top}") }
                row { ValueRow("Half mix", colorpick.mix.half) }
                row { ValueRow("White luminance", "%.3f".format(colorpick.luminance.white)) }
            }
            val agentedit = insights.agentedit
            CardSection("Agent editor") {
                row { Text(agentedit.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Look", "${agentedit.looks.preset.color} · ${agentedit.looks.preset.eyes} · ${agentedit.looks.preset.accessory}") }
                row { ValueRow("Shuffled", "${agentedit.looks.shuffled.color} · ${agentedit.looks.shuffled.eyes}") }
                row { ValueRow("Fields", agentedit.fields.admin.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("First step", agentedit.steps.first ?: "—") }
            }
            val dashboardkinds = insights.dashboardkinds
            CardSection("Dashboard kinds") {
                row { Text(dashboardkinds.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Funnel", "${dashboardkinds.funnel.size} steps · ${dashboardkinds.funnel.firstOrNull()?.value ?: 0.0}") }
                row { ValueRow("Parts", dashboardkinds.parts.joinToString(" · ") { "${it.label} ${it.pct}%" }) }
                row { ValueRow("Calendar", "${dashboardkinds.grid.weeks} weeks · ${dashboardkinds.grid.cells.size} cells") }
                row { ValueRow("Ticks", "${dashboardkinds.ticks.ok} · ${dashboardkinds.ticks.slow} · ${dashboardkinds.ticks.down}") }
            }
            val teamboard = insights.teamboard
            CardSection("Team board") {
                row { Text(teamboard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sectors", teamboard.sections.joinToString(", ") { it.title ?: it.key }.ifEmpty { "—" }) }
                row { ValueRow("Chart", teamboard.chart.joinToString(", ") { it.title ?: it.key }.ifEmpty { "—" }) }
                row { ValueRow("Map", teamboard.map.joinToString(", ") { it.title ?: it.key }.ifEmpty { "—" }) }
                row { ValueRow("Rows", teamboard.rows.size.toString()) }
            }
            val sheetedit = insights.sheetedit
            CardSection("Sheet editor") {
                row { Text(sheetedit.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Formula", sheetedit.insert.text) }
                row { ValueRow("Swapped", sheetedit.insert.swapped) }
                row { ValueRow("Cell", "${sheetedit.labels.cell} · ${sheetedit.labels.box}") }
                row { ValueRow("Lines", (sheetedit.segments.size / 4).toString()) }
            }
            val devicenotices = insights.devicenotices
            CardSection("Device notices") {
                row { Text(devicenotices.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Device", devicenotices.notices.join?.device ?: "—") }
                row { ValueRow("Tool", devicenotices.notices.tool?.tool ?: "—") }
                row { ValueRow("Waiting", devicenotices.waits.waiting?.device ?: "—") }
                row { ValueRow("Hosts", devicenotices.devices.hosts.joinToString(", ").ifEmpty { "—" }) }
            }
            val presence = insights.presence
            CardSection("Presence") {
                row { Text(presence.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Availability", presence.availability.joinToString(" · ") { "${it.choice} → ${it.presence}" }) }
                row { ValueRow("Draft", "${presence.draft.availability} · ${presence.draft.emoji ?: ""} ${presence.draft.text}") }
                row { ValueRow("Faces", "${presence.faces.working} · ${presence.faces.waiting} · ${presence.faces.held}") }
                row { ValueRow("Words", "${presence.words.online} · ${presence.words.idle} · ${presence.words.waiting}") }
            }
            val docedit = insights.docedit
            CardSection("Document editor") {
                row { Text(docedit.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Runs", "${docedit.runs.text} → ${docedit.runs.slice}") }
                row { ValueRow("Diff", docedit.diff.middle?.let { "at ${it.at} + ${it.insert}" } ?: "—") }
                row { ValueRow("Styles", docedit.styles.joinToString(", ")) }
                row { ValueRow("Numbers", docedit.blocks.numbers.joinToString(" · ") { "${it.id}:${it.number}" }.ifEmpty { "—" }) }
            }
            val liveroom = insights.liveroom
            CardSection("Live room") {
                row { Text(liveroom.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Status", "${liveroom.statuses.saved} · ${liveroom.statuses.saving} · ${liveroom.statuses.kept}") }
                row { ValueRow("Here", liveroom.here.shown.joinToString(", ") { it.name }.ifEmpty { "—" }) }
                row { ValueRow("Where", liveroom.wheres.range.label ?: liveroom.wheres.range.kind) }
                row { ValueRow("Office", "${liveroom.office.sheets} · ${liveroom.office.deck} · ${liveroom.office.word}") }
            }
            val liveroutes = insights.liveroutes
            CardSection("Live routes") {
                row { Text(liveroutes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Screens", liveroutes.screens.joinToString(" · ") { "${it.kind} → ${it.screen}" }) }
                row { ValueRow("Slide", liveroutes.routes.slide.pathname) }
                row { ValueRow("Presenting", "${liveroutes.routes.showAt.params["at"] ?: "—"} · ${liveroutes.routes.showFollow.params["follow"] ?: "—"}") }
                row { ValueRow("Tools", liveroutes.tools.joinToString(", ") { it.tool }) }
            }
            val toolreview = insights.toolreview
            CardSection("Tool review") {
                row { Text(toolreview.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Steps", toolreview.steps.catalog.joinToString(" → ")) }
                row { ValueRow("Pending", toolreview.pending.toString()) }
                row { ValueRow("Subjects", toolreview.subjects.joinToString(", ") { it.label }.ifEmpty { "—" }) }
                row { ValueRow("Chosen", toolreview.state.chosen) }
            }
            val chatpeek = insights.chatpeek
            CardSection("Chat peek") {
                row { Text(chatpeek.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pull", "%.0f".format(chatpeek.pull.past)) }
                row { ValueRow("Who", chatpeek.who.dm ?: chatpeek.who.last ?: "—") }
                row { ValueRow("Team", chatpeek.team.peekers.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Faces", chatpeek.team.wide.faces.toString()) }
            }
            val waitingnow = insights.waitingnow
            CardSection("Waiting now") {
                row { Text(waitingnow.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Waiting", waitingnow.count.toString()) }
                row { ValueRow("First", waitingnow.stack.first?.title ?: "—") }
                row { ValueRow("Finished", waitingnow.finished.joinToString(", ") { it.what ?: it.kind }.ifEmpty { "—" }) }
                row { ValueRow("Greeting", waitingnow.greeting.kind) }
            }
            val authinvites = insights.authinvites
            CardSection("Invite links") {
                row { Text(authinvites.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Token", if (authinvites.tokens.good) "ok" else "—") }
                row { ValueRow("Email invite", authinvites.invites.email?.kind ?: "—") }
                row { ValueRow("After sign-in", authinvites.invites.afterLink?.kind ?: "—") }
                row { ValueRow("Steps", authinvites.steps.joinToString(" → ")) }
            }
            val chatsarrange = insights.chatsarrange
            CardSection("Chats layout") {
                row { Text(chatsarrange.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Order", chatsarrange.parsed.layout.order.joinToString(" → ")) }
                row { ValueRow("Hidden", chatsarrange.parsed.layout.hidden.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("First chat", chatsarrange.chats.first?.channelId ?: "—") }
                row { ValueRow("Handoff", chatsarrange.handoffs.toPush?.kind ?: "—") }
            }
            val teamlines = insights.teamlines
            CardSection("Team lines") {
                row { Text(teamlines.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Waiting", teamlines.waiting.joinToString(", ") { it.agentName }.ifEmpty { "—" }) }
                row { ValueRow("Working", teamlines.working.joinToString(", ") { it.agentName }.ifEmpty { "—" }) }
                row { ValueRow("Free", teamlines.free.joinToString(", ") { it.agentName }.ifEmpty { "—" }) }
                row { ValueRow("Spend", "${teamlines.spend.money.kind} · %.2f".format(teamlines.spend.money.fraction)) }
            }
            val signinsteps = insights.signinsteps
            CardSection("Sign-in steps") {
                row { Text(signinsteps.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Steps", signinsteps.steps.joinToString(" → ")) }
                row { ValueRow("Path", signinsteps.step.path) }
                row { ValueRow("Depth", signinsteps.depth.two.toString()) }
                row { ValueRow("Threads", signinsteps.threads.working.joinToString(", ").ifEmpty { "—" }) }
            }
            val pickersections = insights.pickersections
            CardSection("Picker lists") {
                row { Text(pickersections.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sections", pickersections.sections.joinToString(", ") { it.title ?: it.key }) }
                row { ValueRow("Levels", pickersections.levels.joinToString(", ")) }
                row { ValueRow("Connectors", pickersections.hrefs.root) }
                row { ValueRow("Search from", pickersections.searchFrom.toString()) }
            }
            val missiontrack = insights.missiontrack
            CardSection("Mission track") {
                row { Text(missiontrack.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Track", missiontrack.track.items.joinToString(" · ")) }
                row { ValueRow("Progress", "${missiontrack.progress.items.firstOrNull() ?: 0} / ${missiontrack.progress.items.getOrNull(1) ?: 0}") }
                row { ValueRow("Waiting", missiontrack.mission.waiting.toString()) }
                row { ValueRow("Sessions", missiontrack.sessions.live.joinToString(", ").ifEmpty { "—" }) }
            }
            val pixelstrips = insights.pixelstrips
            CardSection("Pixel strips") {
                row { Text(pixelstrips.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Strip", "${pixelstrips.strip.width} · ${pixelstrips.strip.cells} cells") }
                row { ValueRow("Month", "${pixelstrips.month.now.days} days · ${pixelstrips.month.cells} cells") }
                row { ValueRow("Colors", pixelstrips.strip.runs.joinToString(", ") { it.color }) }
                row { ValueRow("Sprite", pixelstrips.tones.spriteSky) }
            }
            val importphone = insights.importphone
            CardSection("Agent import") {
                row { Text(importphone.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Agents", importphone.agents.joinToString(", ") { it.name }.ifEmpty { "—" }) }
                row { ValueRow("Coming", importphone.groups.joinToString(" · ") { "${it.kind} ${it.coming}/${it.total}" }.ifEmpty { "—" }) }
                row { ValueRow("Arrived", "${importphone.counts.done} / ${importphone.counts.total}") }
                row { ValueRow("Landing", importphone.landing.single?.href ?: "Agents") }
                row { ValueRow("Paste", importphone.paste.link ?: "—") }
            }
            val taskmanager = insights.taskmanager
            CardSection("Task manager") {
                row { Text(taskmanager.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Working", taskmanager.agent.working.toString()) }
                row { ValueRow("Waiting", taskmanager.agent.waiting.toString()) }
                row { ValueRow("On you", taskmanager.grouped.you.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Busy", taskmanager.busy.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Badge", "${taskmanager.badge.mark} · ${taskmanager.badge.count}") }
            }
            val approvalcard = insights.approvalcard
            CardSection("Approval card") {
                row { Text(approvalcard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Requests", approvalcard.card.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Waiting", "${approvalcard.scope.waiting} · ${approvalcard.scope.ids.size}") }
                row { ValueRow("Runs", approvalcard.runs.joinToString(" · ") { it.joinToString("+") }.ifEmpty { "—" }) }
                row { ValueRow("Phases", "${approvalcard.phases.queued} · ${approvalcard.phases.running}") }
                row { ValueRow("Digest", approvalcard.digest.rows.joinToString(" · ") { "${it.title} ${it.count}" }.ifEmpty { "—" }) }
            }
            val artifacts = insights.artifacts
            CardSection("Artifact kinds") {
                row { Text(artifacts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kinds", artifacts.kinds.joinToString(", ")) }
                row { ValueRow("Files", artifacts.refs.joinToString(", ") { it.kind }.ifEmpty { "—" }) }
                row { ValueRow("Patch", "+${artifacts.patch.counts.added} / -${artifacts.patch.counts.removed}") }
                row { ValueRow("Download", artifacts.names.document) }
                row { ValueRow("Preview", artifacts.preview.joinToString(" · ").ifEmpty { "—" }) }
            }
            val liveblocks = insights.liveblocks
            CardSection("Live blocks") {
                row { Text(liveblocks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Events", liveblocks.events.ready?.type ?: "—") }
                row { ValueRow("Poll", liveblocks.poll.tallies.joinToString(" · ") { "${it.label} ${it.voters.size}" }.ifEmpty { "—" }) }
                row { ValueRow("Answered", liveblocks.poll.answered.toString()) }
                row { ValueRow("Changes", liveblocks.state.changesKeys.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Reconnect", "${liveblocks.backoff.step4} / ${liveblocks.backoff.capped}") }
            }
            val fencedblocks = insights.fencedblocks
            CardSection("Fenced blocks") {
                row { Text(fencedblocks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Chart", "${fencedblocks.chart.kind} · ${fencedblocks.chart.title}") }
                row { ValueRow("Labels", fencedblocks.chart.labels.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Point", fencedblocks.point) }
                row { ValueRow("Value", fencedblocks.value.money) }
                row { ValueRow("Code", "${fencedblocks.code.label} · ${fencedblocks.code.lines.size}") }
            }
            val billingplans = insights.billingplans
            CardSection("Billing plans") {
                row { Text(billingplans.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Holds", billingplans.holds.joinToString(", ")) }
                row { ValueRow("Paid", billingplans.paid.plan ?: "—") }
                row { ValueRow("Offer", billingplans.offer?.name ?: "—") }
                row { ValueRow("Discount", billingplans.discount?.let { "${it.percent}%" } ?: "—") }
                row { ValueRow("Move", billingplans.move.joinToString(", ").ifEmpty { "—" }) }
            }
            val appshell = insights.appshell
            CardSection("App shell") {
                row { Text(appshell.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Icons", appshell.icons.joinToString(", ")) }
                row { ValueRow("Default", "${appshell.defaultIcon} · ${appshell.phoneIcon}") }
                row { ValueRow("Made", appshell.madeId) }
                row { ValueRow("Pages", appshell.pages.take(6).joinToString(", ") { it.id }) }
                row { ValueRow("Path", appshell.paths.agent ?: "—") }
            }
            val chatnotices = insights.chatnotices
            CardSection("Chat notices") {
                row { Text(chatnotices.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Notice", chatnotices.notice?.kind ?: "—") }
                row { ValueRow("Routine", chatnotices.routine ?: "—") }
                row { ValueRow("Handle", chatnotices.handle ?: "—") }
                row { ValueRow("Settled", chatnotices.settled.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Stopped", chatnotices.stopped?.byName ?: "—") }
            }
            val storagescopes = insights.storagescopes
            CardSection("Storage and scopes") {
                row { Text(storagescopes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Providers", storagescopes.providers.joinToString(", ")) }
                row { ValueRow("Regions", storagescopes.regions.toString()) }
                row { ValueRow("Groups", storagescopes.groups.size.toString()) }
                row { ValueRow("Granted", "${storagescopes.summary.granted} / ${storagescopes.summary.total}") }
                row { ValueRow("Bucket", storagescopes.inputs.r2.bucket) }
            }
            val chatreach = insights.chatreach
            CardSection("Chat reach") {
                row { Text(chatreach.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Usage", "${chatreach.usage?.line?.model ?: "—"} · ${chatreach.usage?.line?.tokens ?: 0}") }
                row { ValueRow("Topic", chatreach.topicsOf.dev) }
                row { ValueRow("Reach", chatreach.reach.joinToString(", ") { it.handle }.ifEmpty { "—" }) }
                row { ValueRow("Handoffs", chatreach.handoffs.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Warnings", chatreach.warnings.joinToString(", ").ifEmpty { "—" }) }
            }
            val chatcomposer = insights.chatcomposer
            CardSection("Composer") {
                row { Text(chatcomposer.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("References", chatcomposer.parts.joinToString("") { it.text }) }
                row { ValueRow("Resolved", chatcomposer.resolved?.id ?: "—") }
                row { ValueRow("Query", chatcomposer.query?.query ?: "—") }
                row { ValueRow("Draft", chatcomposer.drafts.refreshed?.text ?: "—") }
                row { ValueRow("Fold", chatcomposer.fold?.let { "${it.more} more" } ?: "—") }
            }
            val usagelimits = insights.usagelimits
            CardSection("Usage limits") {
                row { Text(usagelimits.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pause", usagelimits.pause?.let { "${it.state} · ${it.percent}%" } ?: "—") }
                row { ValueRow("Wait", usagelimits.wait?.let { "${it.count} · ${it.closed?.reason ?: "—"}" } ?: "—") }
                row { ValueRow("Fix", usagelimits.fix.budget ?: usagelimits.fix.model ?: "—") }
                row { ValueRow("Members", usagelimits.members.full?.joinToString(" / ") ?: "—") }
                row { ValueRow("Storage", usagelimits.storage.level?.level ?: "—") }
            }
            val approvalwords = insights.approvalwords
            CardSection("Approval details") {
                row { Text(approvalwords.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Reads", if (approvalwords.reads.scope) "yes" else "no") }
                row { ValueRow("Letter", approvalwords.letter?.subject ?: "—") }
                row { ValueRow("Values", approvalwords.values.mapNotNull { it.firstOrNull() }.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Waits for", approvalwords.waits.group ?: "—") }
                row { ValueRow("Outcome", approvalwords.outcome.covering) }
            }
            val errorfacts = insights.errorfacts
            CardSection("Error facts") {
                row { Text(errorfacts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Unreachable", errorfacts.unreachable.joinToString(", ") { it.toString() }.ifEmpty { "—" }) }
                row { ValueRow("Send", "${if (errorfacts.send.waits) "waits" else "fails"} · ${errorfacts.send.kept ?: "—"}") }
                row { ValueRow("Fix", errorfacts.fix.model ?: errorfacts.fix.key ?: "—") }
                row { ValueRow("Words", errorfacts.words.reason ?: "—") }
                row { ValueRow("Flags", errorfacts.flagged.fraud ?: "—") }
            }
            val machinesetup = insights.machinesetup
            CardSection("Computer setup") {
                row { Text(machinesetup.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Code", machinesetup.codes.formatted) }
                row { ValueRow("Pair", machinesetup.commands.pair) }
                row { ValueRow("Location", machinesetup.location.`object` ?: "—") }
                row { ValueRow("Folder", machinesetup.folders.name) }
                row { ValueRow("Disk", machinesetup.storage?.let { "${it.usedGb} / ${it.sizeGb} GB" } ?: "—") }
            }
            val listslimits = insights.listslimits
            CardSection("Lists and limits") {
                row { Text(listslimits.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Context", listslimits.context.sizes.joinToString(", ")) }
                row { ValueRow("Within", listslimits.context.within.toString()) }
                row { ValueRow("Fields", "instructions ${listslimits.fields.instructions ?: 0} · memory ${listslimits.fields.memory ?: 0}") }
                row { ValueRow("Mine", listslimits.owners.split.mine.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Retry", "${if (listslimits.retry.busy) "busy" else "no"} · ${listslimits.retry.delayProxy}") }
            }
            val auditrows = insights.auditrows
            CardSection("Audit rows") {
                row { Text(auditrows.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Shows", auditrows.shows.joinToString(", ")) }
                row { ValueRow("About", auditrows.row.hint ?: "—") }
                row { ValueRow("Where", auditrows.row.`where` ?: "—") }
                row { ValueRow("Behind", auditrows.behind.routine?.kind ?: "—") }
                row { ValueRow("Outcome", auditrows.outcomes.refused?.key ?: "—") }
            }
            val skilllinks = insights.skilllinks
            CardSection("Skill links") {
                row { Text(skilllinks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Picked", skilllinks.picks.all.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Repo", skilllinks.link.repo) }
                row { ValueRow("Hidden", skilllinks.hidden?.connection ?: "—") }
                row { ValueRow("Update", skilllinks.update.waiting ?: "—") }
                row { ValueRow("Changes", skilllinks.changes.joinToString(", ").ifEmpty { "—" }) }
            }
            val computerentry = insights.computerentry
            CardSection("Agent computer") {
                row { Text(computerentry.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Available", computerentry.entry["available"] ?: "—") }
                row { ValueRow("Asks", "${computerentry.entry["asks"] ?: "—"} · ${computerentry.entry["driving"] ?: "—"}") }
                row { ValueRow("Cause", computerentry.cause) }
                row { ValueRow("Stage", computerentry.surface.available) }
                row { ValueRow("Kind", computerentry.kinds.cloud) }
            }
            val clientvitals = insights.clientvitals
            CardSection("Client vitals") {
                row { Text(clientvitals.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Lag", "${clientvitals.lag.p95 ?: "—"} / ${clientvitals.lag.max ?: "—"} ms") }
                row { ValueRow("Heap", clientvitals.report.heap?.let { "${it / 1_048_576} MB" } ?: "—") }
                row { ValueRow("First rows", clientvitals.marks.rows?.let { "$it ms" } ?: "—") }
                row { ValueRow("Startup", clientvitals.startup.measured.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Platforms", clientvitals.platforms.joinToString(", ")) }
            }
            val accesslevels = insights.accesslevels
            CardSection("Access levels") {
                row { Text(accesslevels.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Levels", accesslevels.levelList.joinToString(", ")) }
                row { ValueRow("Resources", "${accesslevels.resources.connectors} / ${accesslevels.resources.builtins}") }
                row { ValueRow("GitHub", accesslevels.levels.github) }
                row { ValueRow("Files only", accesslevels.words.sandboxRead) }
                row { ValueRow("Next", accesslevels.next.none) }
            }
            val appclients = insights.appclients
            CardSection("App clients") {
                row { Text(appclients.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Server", "${appclients.serverName} · ${appclients.tokenPlaceholder}") }
                row { ValueRow("Chat", appclients.clients.chatNames.joinToString(", ")) }
                row { ValueRow("Code", "${appclients.clients.code} · ${appclients.clients.codeNames.firstOrNull() ?: "—"}") }
                row { ValueRow("Claude Code", appclients.commands.claudeCode) }
                row { ValueRow("Cursor", appclients.links.cursor) }
            }
            val agentwork = insights.agentwork
            CardSection("Agent work") {
                row { Text(agentwork.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Working", "${agentwork.line.working.text} · ${agentwork.line.working.time ?: "—"}") }
                row { ValueRow("Helping", agentwork.line.handing?.place?.name ?: "—") }
                row { ValueRow("Times", "${agentwork.times.minutes ?: "—"} · ${agentwork.times.hours ?: "—"}") }
                row { ValueRow("Returns", agentwork.returns.faces.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Chip", agentwork.thread.word) }
            }
            val agentowners = insights.agentowners
            CardSection("Agent owners") {
                row { Text(agentowners.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Role", "${agentowners.owner.role.kind} · ${agentowners.owner.role.id ?: "—"}") }
                row { ValueRow("Split", "${agentowners.split.can} / ${agentowners.split.cannot}") }
                row { ValueRow("Sectors", "${agentowners.sectors.count} · ${agentowners.sectors.ungrouped}") }
                row { ValueRow("Outcome", "${agentowners.outcome.done} · ${agentowners.outcome.partial}") }
                row { ValueRow("Owner set", agentowners.said.setKey) }
            }
            val approvalreview = insights.approvalreview
            CardSection("Approval review") {
                row { Text(approvalreview.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Action", "${approvalreview.kinds.merge.action} · ${approvalreview.kinds.merge.risk}") }
                row { ValueRow("Target", approvalreview.target.repo ?: "—") }
                row { ValueRow("Warning", approvalreview.warning.warning ?: "—") }
                row { ValueRow("Phase", approvalreview.phase.asking ?: "—") }
                row { ValueRow("Change", approvalreview.change.kind ?: "—") }
            }
            val machineoutages = insights.machineoutages
            CardSection("Machine outages") {
                row { Text(machineoutages.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Computer", "${machineoutages.notice.computer} · ${machineoutages.notice.tasks}") }
                row { ValueRow("Visible", "${machineoutages.visible.count} · ${machineoutages.visible.first ?: "—"}") }
                row { ValueRow("Targets", "${machineoutages.targets.enabled} / ${machineoutages.targets.count}") }
                row { ValueRow("Default", machineoutages.keys.`default` ?: "—") }
                row { ValueRow("Waits", if (machineoutages.waits.offline) "offline" else "—") }
            }
            val routineview = insights.routineview
            CardSection("Routine view") {
                row { Text(routineview.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pixel", "${routineview.pixels.first?.status ?: "—"} · ${routineview.pixels.count}") }
                row { ValueRow("Outcome", routineview.outcomes.waiting.key) }
                row { ValueRow("Fix", routineview.fix.resume ?: "—") }
                row { ValueRow("Week", routineview.health.week.firstOrNull()?.key ?: "—") }
                row { ValueRow("Per day", "${routineview.perDay.hourly} · ${routineview.perDay.cron}") }
            }
            val deletion = insights.deletion
            CardSection("Deletion") {
                row { Text(deletion.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Banner", deletion.deletion.banner) }
                row { ValueRow("Deletable", "${deletion.workspaces.deletable.count} · ${deletion.workspaces.other.count}") }
                row { ValueRow("Frozen", if (deletion.settings.frozen) "yes" else "no") }
                row { ValueRow("Proof", deletion.proof.email) }
                row { ValueRow("Ways", deletion.ways.org.people) }
            }
            val computerqueue = insights.computerqueue
            CardSection("Computer queue") {
                row { Text(computerqueue.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Working", "${computerqueue.queue.working} · ${computerqueue.queue.waiting}") }
                row { ValueRow("Purpose", computerqueue.purpose.you.key) }
                row { ValueRow("Left", computerqueue.left.left?.key ?: "—") }
                row { ValueRow("All started", computerqueue.allStarted?.let { "$it min" } ?: "—") }
                row { ValueRow("Fan", computerqueue.fan.out?.let { it.called.toString() } ?: "—") }
            }
            val agentbrain = insights.agentbrain
            CardSection("Agent brain") {
                row { Text(agentbrain.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Default", agentbrain.defaultAutonomy) }
                row { ValueRow("Setup", agentbrain.setup.computer?.model ?: "—") }
                row { ValueRow("Now", "${agentbrain.results.outcome.done} · ${agentbrain.results.outcome.missed}") }
                row { ValueRow("Start", agentbrain.start.computer?.computer ?: "—") }
                row { ValueRow("Facts", agentbrain.facts.list.getOrNull(2)?.text ?: "—") }
            }
            val longwork = insights.longwork
            CardSection("Long work") {
                row { Text(longwork.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Working", "${longwork.lines.working.key} · ${longwork.lines.working.values["minutes"] ?: "—"}") }
                row { ValueRow("Duration", longwork.duration.minutes.key) }
                row { ValueRow("Waiting", longwork.lines.asking.key) }
                row { ValueRow("Status", longwork.status.two.key) }
                row { ValueRow("Blocked", longwork.blocked.paused?.key ?: "—") }
            }
            val righthand = insights.righthand
            CardSection("Right hand") {
                row { Text(righthand.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Name", righthand.defaultName) }
                row { ValueRow("Right hand", if (righthand.flags.rightHand) "yes" else "no") }
                row { ValueRow("Memory", "${righthand.memory.size} · ${righthand.memory.firstOrNull()?.items?.size ?: 0}") }
                row { ValueRow("Yours", righthand.mine.own?.kind ?: righthand.mine.key?.kind ?: "—") }
                row { ValueRow("Cards", righthand.cards.connect.firstOrNull() ?: "—") }
            }
            val onboarding = insights.onboarding
            CardSection("Onboarding") {
                row { Text(onboarding.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Presets", onboarding.presets.joinToString(", ") { it.id }) }
                row { ValueRow("Step", "${onboarding.rail.area.at} · ${onboarding.rail.celebrate.at}") }
                row { ValueRow("Count", onboarding.count.agent?.joinToString(" / ") ?: "—") }
                row { ValueRow("Phone", onboarding.phone.open.at) }
                row { ValueRow("Landing", onboarding.landing.skipped) }
            }
            val rolesmatrix = insights.rolesmatrix
            CardSection("Roles") {
                row { Text(rolesmatrix.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Max", "${rolesmatrix.limits.max} · ${rolesmatrix.limits.steps}") }
                row { ValueRow("Computers", "${rolesmatrix.computers.level} / ${rolesmatrix.computers.base}") }
                row { ValueRow("Agents", "${rolesmatrix.state.agents.own} · ${rolesmatrix.state.agents.level}") }
                row { ValueRow("Channels", rolesmatrix.channels.kind) }
                row { ValueRow("Order", rolesmatrix.summary.order.joinToString(", ")) }
            }
            val audience = insights.audience
            CardSection("Audience") {
                row { Text(audience.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Mode", audience.modes.joinToString(", ")) }
                row { ValueRow("People", "${audience.audience.people.userIds.joinToString(", ")} / ${audience.audience.people.roleIds.size}") }
                row { ValueRow("Can talk", "${audience.flags.agent.canTalk} · ${audience.flags.agent.plan ?: "—"}") }
                row { ValueRow("Call in", audience.call.member ?: "—") }
                row { ValueRow("Hidden", audience.hidden.size.toString()) }
            }
            val timeline = insights.timeline
            CardSection("Timeline") {
                row { Text(timeline.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", "${timeline.counts.rows} · ${timeline.counts.days} days") }
                row { ValueRow("Grouped", "${timeline.keys.grouped} · ${timeline.keys.quoted} quoted") }
                row { ValueRow("Pending", "${timeline.keys.pending} · ${timeline.keys.unshown} hidden") }
                row { ValueRow("Last", timeline.posted.last ?: "—") }
                row { ValueRow("Order", timeline.order.joinToString(", ").ifEmpty { "—" }) }
            }
            val threadranges = insights.threadranges
            CardSection("Threads") {
                row { Text(threadranges.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Suggestion", threadranges.suggested?.let { "${it.first} → ${it.last}" } ?: "—") }
                row { ValueRow("Span", threadranges.span) }
                row { ValueRow("Selected", "${threadranges.selection.count} · ${threadranges.selection.left.size} left") }
                row { ValueRow("Hidden", threadranges.hidden.size.toString()) }
                row { ValueRow("Chips", threadranges.threads.chips.joinToString(", ")) }
                row { ValueRow("Work", "${threadranges.threads.work} · ${threadranges.title}") }
            }
            val voicenotes = insights.voicenotes
            CardSection("Voice notes") {
                row { Text(voicenotes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Clip", "${voicenotes.voice.clock} · ${if (voicenotes.voice.expired) "expired" else "kept"}") }
                row { ValueRow("Typed", "${voicenotes.parts.typed.ifEmpty { "—" }} · ${if (voicenotes.parts.words != null) "words" else "none"}") }
                row { ValueRow("Limits", "${voicenotes.limits.minMs} – ${voicenotes.limits.maxMs} ms") }
                row { ValueRow("Wave", "${voicenotes.wave.size} · ${voicenotes.checks.kept}x") }
                row { ValueRow("Store", voicenotes.store.path) }
            }
            val quotepassages = insights.quotepassages
            CardSection("Quotes") {
                row { Text(quotepassages.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Passage", quotepassages.passage.lineSequence().firstOrNull() ?: "—") }
                row { ValueRow("Inserted", "${quotepassages.inserted.caret} · ${quotepassages.inserted.text.lines().size} lines") }
                row { ValueRow("Remembered", "${quotepassages.remember.count} · ${quotepassages.remember.drafts} drafts") }
                row { ValueRow("Posted", quotepassages.posted.size.toString()) }
                row { ValueRow("Limits", "${quotepassages.limits.maxQuotes} · ${quotepassages.limits.chars}") }
            }
            val channelrefs = insights.channelrefs
            CardSection("Channel refs") {
                row { Text(channelrefs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Names", channelrefs.names.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Typing", "#${channelrefs.query.query} · ${channelrefs.written.caret}") }
                row { ValueRow("Options", channelrefs.options.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Stored", channelrefs.stored ?: "—") }
                row { ValueRow("At", channelrefs.at?.let { "${it.start} · ${it.name}" } ?: "—") }
            }
            val linkpills = insights.linkpills
            CardSection("Link pills") {
                row { Text(linkpills.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Address", linkpills.pull?.text ?: "—") }
                row { ValueRow("Service", "${linkpills.pull?.service ?: "—"} · ${linkpills.pull?.kind ?: "—"}") }
                row { ValueRow("Repository", linkpills.repo ?: "—") }
                row { ValueRow("Words", "${linkpills.sheet ?: "—"} · ${linkpills.customer ?: "—"}") }
                row { ValueRow("Limits", "${linkpills.limits.services} · ${linkpills.limits.pages}") }
                row { ValueRow("Owner", linkpills.checks.host) }
            }
            val msgmarks = insights.msgmarks
            CardSection("Marks") {
                row { Text(msgmarks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Unread", "${msgmarks.totals.all} · ${msgmarks.totals.badge}") }
                row { ValueRow("Total", "${msgmarks.totals.dms} DMs · ${msgmarks.totals.mentions} mentions") }
                row { ValueRow("Threads", "${msgmarks.threads.count} · ${msgmarks.threads.waiting} waiting") }
                row { ValueRow("Seen", msgmarks.seen.id ?: "—") }
                row { ValueRow("Pins", "${msgmarks.pins.thread.size} · ${msgmarks.pins.all}") }
                row { ValueRow("Title", msgmarks.titles.first) }
            }
            val consultations = insights.consultations
            CardSection("Consultations") {
                row { Text(consultations.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Subject", consultations.subject) }
                row { ValueRow("Consulted", "${consultations.consultations.size} · ${consultations.consultations.count { it.answered }} answered") }
                row { ValueRow("Time", "${consultations.times.live.key} ${consultations.times.live.time} · ${consultations.times.took.time}") }
                row { ValueRow("Preview", consultations.preview) }
                row { ValueRow("Limits", "${consultations.limits.minutes} min · ${consultations.limits.subjectChars}") }
            }
            val chartspec = insights.chartspec
            CardSection("Chart") {
                row { Text(chartspec.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Spec", "${chartspec.spec.title} · ${chartspec.spec.kind}") }
                row { ValueRow("Point", chartspec.point) }
                row { ValueRow("Values", chartspec.values.joinToString(" · ")) }
                row { ValueRow("Table", "${chartspec.table.header.joinToString(" · ")} (${chartspec.table.rows.size})") }
                row { ValueRow("Segments", "${chartspec.segments.size} · ${chartspec.shares.joinToString(" / ") { "${Math.round(it * 100)}%" }}") }
                row { ValueRow("Number", "${chartspec.number.value ?: "—"} · ${chartspec.number.delta ?: "—"}") }
            }
            val choicecards = insights.choicecards
            CardSection("Choice card") {
                row { Text(choicecards.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Letters", choicecards.letters.joinToString(" ")) }
                row { ValueRow("Step", "${choicecards.first.step} / ${choicecards.questions.size}") }
                row { ValueRow("Picks", choicecards.second.picks.joinToString(" · ") { it?.toString() ?: "—" }) }
                row { ValueRow("Summary", choicecards.summary.joinToString(" · ") { "${it.letter} ${it.label}" }) }
                row { ValueRow("Reply", "${choicecards.reply.rows?.size ?: 0} · ${choicecards.reply.line.replace("\n", " / ")}") }
            }
            val recents = insights.recents
            CardSection("Recents") {
                row { Text(recents.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Places", recents.places.joinToString(" · ") { it.name }) }
                row { ValueRow("Visit", "${recents.visit.told.joinToString(" · ")} · ${if (recents.visit.again) "again" else "once"}") }
                row { ValueRow("Load", recents.conversations.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Sidebar", "${recents.sidebar.recent.size} · ${recents.list.all.joinToString(", ")}") }
                row { ValueRow("Target", recents.target.path) }
            }
            val msglength = insights.msglength
            CardSection("Message length") {
                row { Text(msglength.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Limits", "${msglength.limits.max} · ${Math.round(msglength.limits.near * 100)}%") }
                row { ValueRow("Counted", "${msglength.sizes.counted} · ${msglength.sizes.tooLong.count { it }} too long") }
                row { ValueRow("Clipped", msglength.long.clipped?.toString() ?: "—") }
                row { ValueRow("Whole", msglength.shown.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Answers", msglength.answers.afterMine.joinToString(", ").ifEmpty { "—" }) }
            }
            val scopegroups = insights.scopegroups
            CardSection("Scopes") {
                row { Text(scopegroups.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Groups", scopegroups.groups.joinToString(" · ") { it.name }) }
                row { ValueRow("Granted", "${scopegroups.summary.granted} / ${scopegroups.summary.total} · ${scopegroups.summary.connectors}") }
                row { ValueRow("Gated", scopegroups.summary.rows.flatMap { it.gated }.joinToString(", ").ifEmpty { "—" }) }
                row { ValueRow("Brands", scopegroups.brands.joinToString(" · ")) }
                row { ValueRow("Grant", scopegroups.keys.grant) }
            }
            val guards = insights.guards
            CardSection("Guards") {
                row { Text(guards.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Redirect", guards.redirects.ok ?: "—") }
                row { ValueRow("Refused", listOf(guards.redirects.open, guards.redirects.control, guards.redirects.backslash).count { it != null }.toString()) }
                row { ValueRow("Sign in", guards.signin.path) }
                row { ValueRow("Leads", guards.signin.invite?.let { "${it.kind} ${it.value}" } ?: "—") }
                row { ValueRow("Workspace", "${guards.workspaces.landing.kind} · ${guards.workspaces.joining ?: "—"}") }
                row { ValueRow("Proofs", "${guards.limits.proofChars} · ${if (guards.proofs.token != null) "valid" else "none"}") }
            }
            val tablecells = insights.tablecells
            CardSection("Table") {
                row { Text(tablecells.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Columns", tablecells.kinds.joinToString(" · ")) }
                row { ValueRow("Cell", "${tablecells.read.text} · ${if (tablecells.read.link) "link" else "text"}") }
                row { ValueRow("Site", tablecells.sites.github ?: "—") }
                row { ValueRow("Preview", "${tablecells.limits.preview} · ${tablecells.limits.previewed}") }
                row { ValueRow("Clipboard", tablecells.tsv.lineSequence().firstOrNull() ?: "—") }
            }
            val msrefs = insights.msrefs
            CardSection("Message refs") {
                row { Text(msrefs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Link", msrefs.paths.thread) }
                row { ValueRow("Quote", msrefs.excerpt.short) }
                row { ValueRow("Reply", "${msrefs.reply.author} ${msrefs.reply.name} · ${msrefs.reply.media ?: "—"}") }
                row { ValueRow("File", msrefs.paths.file) }
                row { ValueRow("Keys", "${msrefs.keys.size} · ${msrefs.links.bad}") }
            }
            val retries = insights.retries
            CardSection("Retries") {
                row { Text(retries.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Steps", retries.steps.joinToString(" · ")) }
                row { ValueRow("Tries", "${retries.limits.busy} · ${retries.limits.restart}") }
                row { ValueRow("Reason", retries.reasons.reason) }
                row { ValueRow("Wait", "${retries.waits.joinToString(" · ")} ms") }
                row { ValueRow("Kinds", retries.kinds.joinToString(" · ")) }
            }
            val powerlid = insights.powerlid
            CardSection("Power") {
                row { Text(powerlid.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", powerlid.state) }
                row { ValueRow("Battery", powerlid.battery?.let { "$it%" } ?: "—") }
                row { ValueRow("Rule", if (powerlid.rule) "Installed" else "None") }
            }
            val tailnet = insights.tailnet
            CardSection("Tailnet") {
                row { Text(tailnet.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Hosts", tailnet.hosts.toString()) }
                row { ValueRow("Tailnet", tailnet.tailnet.toString()) }
                row { ValueRow("DNS", tailnet.dns) }
            }
            val freeday = insights.freeday
            CardSection("Free day") {
                row { Text(freeday.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", freeday.state) }
                row { ValueRow("Bots", freeday.bots.toString()) }
                row { ValueRow("Minutes left", freeday.left.toString()) }
            }
            val teachsteps = insights.teachsteps
            CardSection("Teach mode") {
                row { Text(teachsteps.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Steps", teachsteps.steps.toString()) }
                row { ValueRow("Shots", teachsteps.shots.toString()) }
                row { ValueRow("Place", teachsteps.place) }
            }
            val agentprofiles = insights.agentprofiles
            CardSection("Agent profiles") {
                row { Text(agentprofiles.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Profiles", agentprofiles.profiles.toString()) }
                row { ValueRow("Claude", agentprofiles.claude.toString()) }
                row { ValueRow("Slug", agentprofiles.slug) }
            }
            val msgsearch = insights.msgsearch
            CardSection("Chat search") {
                row { Text(msgsearch.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Hits", msgsearch.hits.toString()) }
                row { ValueRow("Words", msgsearch.words.toString()) }
                row { ValueRow("Excerpt", msgsearch.snippet) }
            }
            val voicetext = insights.voicetext
            CardSection("Voice text") {
                row { Text(voicetext.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Words", voicetext.words.toString()) }
                row { ValueRow("Seconds", voicetext.seconds.toString()) }
                row { ValueRow("Spoken", voicetext.spoken) }
            }
            val docblocks = insights.docblocks
            CardSection("Document blocks") {
                row { Text(docblocks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Blocks", docblocks.blocks.toString()) }
                row { ValueRow("Charts", docblocks.charts.toString()) }
                row { ValueRow("Images", docblocks.images.toString()) }
            }
            val slidelayout = insights.slidelayout
            CardSection("Slide layout") {
                row { Text(slidelayout.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Slides", slidelayout.slides.toString()) }
                row { ValueRow("Visuals", slidelayout.visuals.toString()) }
                row { ValueRow("Kind", slidelayout.kind) }
            }
            val sidethreads = insights.sidethreads
            CardSection("Side threads") {
                row { Text(sidethreads.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Threads", sidethreads.threads.toString()) }
                row { ValueRow("Live", sidethreads.live.toString()) }
                row { ValueRow("Roll-up", sidethreads.rollUp) }
            }
            val docsheets = insights.docsheets
            CardSection("Document sheets") {
                row { Text(docsheets.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sheets", docsheets.sheets.toString()) }
                row { ValueRow("Rows", docsheets.rows.toString()) }
                row { ValueRow("Sheet", docsheets.name) }
            }
            val worknotes = insights.worknotes
            CardSection("Work notes") {
                row { Text(worknotes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sent", worknotes.sent.toString()) }
                row { ValueRow("Left", worknotes.left.toString()) }
                row { ValueRow("Last", worknotes.note) }
            }
            val docmake = insights.docmake
            CardSection("Documents") {
                row { Text(docmake.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Made", docmake.made.toString()) }
                row { ValueRow("Images", docmake.images.toString()) }
                row { ValueRow("Name", docmake.name) }
            }
            val todaydigest = insights.todaydigest
            CardSection("Morning digest") {
                row { Text(todaydigest.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Needs you", todaydigest.needs.toString()) }
                row { ValueRow("Finished", todaydigest.done.toString()) }
                row { ValueRow("Day", todaydigest.day) }
            }
            val handoffs = insights.handoffs
            CardSection("Hand-offs") {
                row { Text(handoffs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Hops", handoffs.hops.toString()) }
                row { ValueRow("Bots", handoffs.bots.toString()) }
                row { ValueRow("Paused", if (handoffs.paused) "Yes" else "No") }
            }
            val chatgoals = insights.chatgoals
            CardSection("Chat goals") {
                row { Text(chatgoals.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Goals", chatgoals.goals.toString()) }
                row { ValueRow("Active", chatgoals.active.toString()) }
                row { ValueRow("Used", chatgoals.percent.toString() + "%") }
            }
            val usagesources = insights.usagesources
            CardSection("Usage sources") {
                row { Text(usagesources.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sources", usagesources.sources.toString()) }
                row { ValueRow("Logs", usagesources.logs.toString()) }
                row { ValueRow("Databases", usagesources.databases.toString()) }
            }
            val usagedb = insights.usagedb
            CardSection("Usage databases") {
                row { Text(usagedb.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", usagedb.rows.toString()) }
                row { ValueRow("Databases", usagedb.databases.toString()) }
                row { ValueRow("File", usagedb.database) }
            }
            val usagelogs = insights.usagelogs
            CardSection("Usage logs") {
                row { Text(usagelogs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Models", usagelogs.models.toString()) }
                row { ValueRow("Tokens", usagelogs.tokens.toString()) }
                row { ValueRow("Cost", "$" + String.format("%.2f", usagelogs.cost)) }
            }
            val phonepush = insights.phonepush
            CardSection("Phone push") {
                row { Text(phonepush.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Devices", phonepush.devices.toString()) }
                row { ValueRow("Queue", phonepush.queue.toString()) }
                row { ValueRow("Collapse", phonepush.collapse) }
            }
            val osnotices = insights.osnotices
            CardSection("Notifications") {
                row { Text(osnotices.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Access", osnotices.access) }
                row { ValueRow("Channel", osnotices.channel) }
                row { ValueRow("Counter", osnotices.seq.toString()) }
            }
            val loginscopes = insights.loginscopes
            CardSection("Logins") {
                row { Text(loginscopes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Mode", loginscopes.mode) }
                row { ValueRow("Members", loginscopes.members.toString()) }
                row { ValueRow("Scope", loginscopes.scope) }
            }
            val planlimits = insights.planlimits
            CardSection("Plan limits") {
                row { Text(planlimits.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Windows", planlimits.windows.toString()) }
                row { ValueRow("Agents", planlimits.agents.toString()) }
                row { ValueRow("State", planlimits.state) }
            }
            val files = insights.filestore
            CardSection("Files") {
                row { Text(files.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Files", files.files.toString()) }
                row { ValueRow("Pages", files.pages.toString()) }
                row { ValueRow("Name", files.name) }
            }
            val skills = insights.skilllibrary
            CardSection("Skills") {
                row { Text(skills.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Skills", skills.skills.toString()) }
                row { ValueRow("Taught", skills.taught.toString()) }
                row { ValueRow("Slug", skills.slug) }
            }
            val acpregistry = insights.acpregistry
            CardSection("ACP registry") {
                row { Text(acpregistry.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Install", acpregistry.kind) }
                row { ValueRow("Agents", acpregistry.agents.toString()) }
                row { ValueRow("Package", acpregistry.packagename) }
            }
            val agentcursor = insights.agentcursor
            CardSection("Agent cursor") {
                row { Text(agentcursor.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Support", agentcursor.support) }
                row { ValueRow("Glide", agentcursor.glide.toString()) }
                row { ValueRow("Reaction", agentcursor.reaction) }
            }
            val telegramshared = insights.telegramshared
            CardSection("Telegram") {
                row { Text(telegramshared.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Channels", telegramshared.channels.toString()) }
                row { ValueRow("Allowed", telegramshared.allowed.toString()) }
                row { ValueRow("Updates", telegramshared.updates.toString()) }
            }
            val botbundle = insights.botbundle
            CardSection("Bot bundle") {
                row { Text(botbundle.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Threads", botbundle.threads.toString()) }
                row { ValueRow("Files", botbundle.files.toString()) }
                row { ValueRow("Parts", botbundle.words) }
            }
            val backupfile = insights.backupfile
            CardSection("Backup file") {
                row { Text(backupfile.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Frames", backupfile.frames.toString()) }
                row { ValueRow("Paths", backupfile.paths.toString()) }
                row { ValueRow("Safe", backupfile.safe) }
            }
            val backups = insights.backups
            CardSection("Backups") {
                row { Text(backups.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Candidates", backups.candidates.toString()) }
                row { ValueRow("Picked", backups.picked) }
                row { ValueRow("Blocked", if (backups.blocked) "Yes" else "No") }
            }
            val botscreens = insights.botscreens
            CardSection("Bot screens") {
                row { Text(botscreens.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Screens", botscreens.screens.toString()) }
                row { ValueRow("Awake", botscreens.awake.toString()) }
                row { ValueRow("Watchers", botscreens.watchers.toString()) }
            }
            val agentsetup = insights.agentsetup
            CardSection("Agent setup") {
                row { Text(agentsetup.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", agentsetup.state) }
                row { ValueRow("Attempt", agentsetup.attempt.toString()) }
                row { ValueRow("Progress", agentsetup.progress.toString()) }
            }
            val agentinput = insights.agentinput
            CardSection("Agent input") {
                row { Text(agentinput.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kind", agentinput.kind) }
                row { ValueRow("Fields", agentinput.fields.toString()) }
                row { ValueRow("Options", agentinput.options.toString()) }
            }
            val characters = insights.characters
            CardSection("Characters") {
                row { Text(characters.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Count", characters.count.toString()) }
                row { ValueRow("Room", characters.room.toString()) }
                row { ValueRow("Agent", characters.agent) }
            }
            val updateresume = insights.updateresume
            CardSection("Update resume") {
                row { Text(updateresume.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Verdict", updateresume.verdict) }
                row { ValueRow("Queued", updateresume.queued.toString()) }
                row { ValueRow("Threads", updateresume.threads.toString()) }
            }
            val appupdate = insights.appupdate
            CardSection("App update") {
                row { Text(appupdate.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", appupdate.state) }
                row { ValueRow("Percent", appupdate.percent.toString()) }
                row { ValueRow("Version", appupdate.version) }
            }
            val cloudexport = insights.cloudexport
            CardSection("Cloud export") {
                row { Text(cloudexport.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Entries", cloudexport.entries.toString()) }
                row { ValueRow("Method", cloudexport.method.toString()) }
                row { ValueRow("CRC", cloudexport.crc.toString()) }
            }
            val mochigeometry = insights.mochigeometry
            CardSection("Mochi geometry") {
                row { Text(mochigeometry.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Eyes", mochigeometry.eyes.toString()) }
                row { ValueRow("Radius", mochigeometry.radius.toString()) }
                row { ValueRow("Points", mochigeometry.points.toString()) }
            }
            val devicelogin = insights.devicelogin
            CardSection("Device login") {
                row { Text(devicelogin.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", devicelogin.state) }
                row { ValueRow("Code", devicelogin.code) }
                row { ValueRow("URL", devicelogin.url) }
            }
            val appsdir = insights.appsdir
            CardSection("Apps directory") {
                row { Text(appsdir.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Listed", appsdir.listed.toString()) }
                row { ValueRow("Unlisted", appsdir.unlisted.toString()) }
                row { ValueRow("Reason", appsdir.reason) }
            }
            val cloudpages = insights.cloudpages
            CardSection("Cloud pages") {
                row { Text(cloudpages.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pages", cloudpages.pages.toString()) }
                row { ValueRow("Hash", cloudpages.hash) }
                row { ValueRow("Sealed", cloudpages.sealed.toString()) }
            }
            val cloudfiles = insights.cloudfiles
            CardSection("Cloud files") {
                row { Text(cloudfiles.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Copies", cloudfiles.copies.toString()) }
                row { ValueRow("Size", cloudfiles.size) }
                row { ValueRow("Budget", cloudfiles.budget) }
            }
            val analytics = insights.analytics
            CardSection("Analytics") {
                row { Text(analytics.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Queued", analytics.queued.toString()) }
                row { ValueRow("Flush at", analytics.flush.toString()) }
                row { ValueRow("Line", analytics.line) }
            }
            val credit = insights.credit
            CardSection("Launch credit") {
                row { Text(credit.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", credit.state) }
                row { ValueRow("Line", credit.line) }
                row { ValueRow("Models", credit.models.toString()) }
            }
            val mailplan = insights.mailplan
            CardSection("Mail plan") {
                row { Text(mailplan.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", mailplan.phase) }
                row { ValueRow("Status", mailplan.status) }
                row { ValueRow("Run", mailplan.run) }
            }
            val ogg = insights.ogg
            CardSection("Ogg/Opus") {
                row { Text(ogg.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Packets", ogg.packets.toString()) }
                row { ValueRow("Pages", ogg.pages.toString()) }
                row { ValueRow("Duration (ms)", ogg.ms.toString()) }
            }
            val cloudcache = insights.cloudcache
            CardSection("Cloud cache") {
                row { Text(cloudcache.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", cloudcache.keys.toString()) }
                row { ValueRow("Pruned", cloudcache.pruned.toString()) }
                row { ValueRow("File", cloudcache.file) }
            }
            val diffcard = insights.diffcard
            CardSection("Diff card") {
                row { Text(diffcard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("File", diffcard.file) }
                row { ValueRow("Added", diffcard.added.toString()) }
                row { ValueRow("Removed", diffcard.removed.toString()) }
            }
            val authreturn = insights.authreturn
            CardSection("Auth return") {
                row { Text(authreturn.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Port", authreturn.port.toString()) }
                row { ValueRow("Path", authreturn.path) }
                row { ValueRow("Hosts", authreturn.hosts.toString()) }
            }
            val pcmaudio = insights.pcmaudio
            CardSection("PCM audio") {
                row { Text(pcmaudio.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Header", pcmaudio.header.toString()) }
                row { ValueRow("Rate", pcmaudio.rate.toString()) }
                row { ValueRow("Duration", pcmaudio.duration.toString()) }
            }
            val mcpbridge = insights.mcpbridge
            CardSection("MCP bridge") {
                row { Text(mcpbridge.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", mcpbridge.keys.toString()) }
                row { ValueRow("Port", mcpbridge.port.toString()) }
                row { ValueRow("Apps", mcpbridge.apps) }
            }
            val appaccounts = insights.appaccounts
            CardSection("App accounts") {
                row { Text(appaccounts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Accounts", appaccounts.accounts.toString()) }
                row { ValueRow("Default", appaccounts.default) }
                row { ValueRow("Text", appaccounts.text) }
            }
            val liveframes = insights.liveframes
            CardSection("Live frames") {
                row { Text(liveframes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tiers", liveframes.tiers.toString()) }
                row { ValueRow("Start", liveframes.start.toString()) }
                row { ValueRow("Skip", liveframes.skip.toString()) }
            }
            val calendardetail = insights.calendardetail
            CardSection("Calendar detail") {
                row { Text(calendardetail.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Bookings", calendardetail.bookings.toString()) }
                row { ValueRow("Day", calendardetail.day) }
                row { ValueRow("Range", calendardetail.range) }
            }
            val whatsnewview = insights.whatsnewview
            CardSection("What's new") {
                row { Text(whatsnewview.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Items", whatsnewview.items.toString()) }
                row { ValueRow("Stat", whatsnewview.stat) }
                row { ValueRow("Button", whatsnewview.button) }
            }
            val forgecard = insights.forgecard
            CardSection("Forge card") {
                row { Text(forgecard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Providers", forgecard.providers.toString()) }
                row { ValueRow("Section", forgecard.section) }
                row { ValueRow("Refresh", forgecard.refresh) }
            }
            val integrationcards = insights.integrationcards
            CardSection("Integration cards") {
                row { Text(integrationcards.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Integrations", integrationcards.integrations.toString()) }
                row { ValueRow("Status", integrationcards.label) }
                row { ValueRow("Data key", integrationcards.key) }
            }
            val flow = insights.flow
            CardSection("Flow") {
                row { Text(flow.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", flow.keys.toString()) }
                row { ValueRow("Key id", flow.id) }
                row { ValueRow("Clock", flow.clock) }
            }
            val viewrules = insights.viewrules
            CardSection("View rules") {
                row { Text(viewrules.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Views", viewrules.views.toString()) }
                row { ValueRow("Ticker", viewrules.ticker.toString()) }
                row { ValueRow("Amber", viewrules.tone_color) }
            }
            val desktopframes = insights.desktopframes
            CardSection("Desktop frames") {
                row { Text(desktopframes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Draw", desktopframes.draw.toString()) }
                row { ValueRow("Awake", desktopframes.awake.toString()) }
                row { ValueRow("Asleep", desktopframes.asleep.toString()) }
            }
            val hubthemes = insights.hubthemes
            CardSection("Hub themes") {
                row { Text(hubthemes.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Themes", hubthemes.themes.toString()) }
                row { ValueRow("Cast", hubthemes.cast.toString()) }
                row { ValueRow("Color", hubthemes.color) }
            }
            val fonts = insights.fonts
            CardSection("Fonts") {
                row { Text(fonts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Families", fonts.families.toString()) }
                row { ValueRow("Windows", fonts.windows.toString()) }
                row { ValueRow("Linux", fonts.linux.toString()) }
            }
            val uploadcanvas = insights.uploadcanvas
            CardSection("Upload canvas") {
                row { Text(uploadcanvas.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Chips", uploadcanvas.chips.toString()) }
                row { ValueRow("Button", uploadcanvas.button) }
                row { ValueRow("Right", uploadcanvas.right.toString()) }
            }
            val planpills = insights.planpills
            CardSection("Plan pills") {
                row { Text(planpills.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Pills", planpills.pills.toString()) }
                row { ValueRow("View", planpills.view) }
                row { ValueRow("Mode", planpills.mode) }
            }
            val minibots = insights.minibots
            CardSection("Mini bots") {
                row { Text(minibots.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Minis", minibots.minis.toString()) }
                row { ValueRow("Body", minibots.body.toString()) }
                row { ValueRow("Canvas", minibots.canvas.toString()) }
            }
            val ticker = insights.ticker
            CardSection("Ticker") {
                row { Text(ticker.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", ticker.rows.toString()) }
                row { ValueRow("Queue", ticker.queue.toString()) }
                row { ValueRow("Progress", ticker.progress.toString()) }
            }
            val recapphone = insights.recapphone
            CardSection("Phone recap") {
                row { Text(recapphone.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Week", recapphone.week) }
                row { ValueRow("Sessions", recapphone.sessions) }
                row { ValueRow("Top agent", recapphone.agent) }
            }
            val sharecard = insights.sharecard
            CardSection("Share card") {
                row { Text(sharecard.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Canvas", "${sharecard.width}×${sharecard.height}") }
                row { ValueRow("Badges", sharecard.badges.toString()) }
                row { ValueRow("Week", sharecard.line) }
            }
            val frames = insights.frames
            CardSection("Frames") {
                row { Text(frames.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Viewport", frames.viewport) }
                row { ValueRow("On screen", frames.onscreen.toString()) }
                row { ValueRow("Gate", frames.gate) }
            }
            val sounds = insights.sounds
            CardSection("Sounds") {
                row { Text(sounds.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Sounds", sounds.sounds.toString()) }
                row { ValueRow("Mochi", sounds.mochi.toString()) }
                row { ValueRow("Volume", sounds.volume.toString()) }
            }
            val subscriptions = insights.subscriptions
            CardSection("Subscriptions") {
                row { Text(subscriptions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("On", subscriptions.on.toString()) }
                row { ValueRow("Ready", subscriptions.ready.toString()) }
                row { ValueRow("Chip", subscriptions.chip) }
            }
            val uploadseq = insights.uploadseq
            CardSection("Upload sequence") {
                row { Text(uploadseq.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", uploadseq.phase) }
                row { ValueRow("Progress", uploadseq.progress.toString()) }
                row { ValueRow("Markers", uploadseq.markers.toString()) }
            }
            val keycombos = insights.keycombos
            CardSection("Key combos") {
                row { Text(keycombos.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Max", keycombos.max.toString()) }
                row { ValueRow("Combo", keycombos.combo) }
                row { ValueRow("Mask", keycombos.mask.toString()) }
            }
            val calendar = insights.calendar
            CardSection("Calendar") {
                row { Text(calendar.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Bookings", calendar.bookings.toString()) }
                row { ValueRow("Day", calendar.day) }
                row { ValueRow("Next", calendar.next) }
            }
            val pillcolors = insights.pillcolors
            CardSection("Pill colors") {
                row { Text(pillcolors.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Palette", pillcolors.palette.toString()) }
                row { ValueRow("Color", pillcolors.color) }
                row { ValueRow("Nearest", pillcolors.nearest) }
            }
            val greeting = insights.greeting
            CardSection("Greeting") {
                row { Text(greeting.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("End", greeting.end.toString()) }
                row { ValueRow("Auto-leave", greeting.leave.toString()) }
                row { ValueRow("Collapse", greeting.collapse.toString()) }
            }
            val wardrobe = insights.wardrobe
            CardSection("Wardrobe") {
                row { Text(wardrobe.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Selection", wardrobe.selection) }
                row { ValueRow("Season", wardrobe.season) }
                row { ValueRow("Resolved", wardrobe.resolved) }
            }
            val islandagents = insights.islandagents
            CardSection("Island agents") {
                row { Text(islandagents.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Name", islandagents.name) }
                row { ValueRow("Color", islandagents.color) }
                row { ValueRow("Pill", islandagents.pill) }
            }
            val hooks = insights.hooks
            CardSection("Hooks") {
                row { Text(hooks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("View", hooks.view) }
                row { ValueRow("Step", hooks.step) }
                row { ValueRow("Line", hooks.line) }
            }
            val fsm = insights.fsm
            CardSection("Island FSM") {
                row { Text(fsm.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", fsm.state) }
                row { ValueRow("Entered", fsm.entered) }
                row { ValueRow("Left", fsm.left) }
            }
            val settingssearch = insights.settingssearch
            CardSection("Settings search") {
                row { Text(settingssearch.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Hit", settingssearch.hit) }
                row { ValueRow("Label", settingssearch.label) }
                row { ValueRow("Words", settingssearch.words.toString()) }
            }
            val updatestate = insights.updatestate
            CardSection("Update state") {
                row { Text(updatestate.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Phase", updatestate.phase) }
                row { ValueRow("Version", updatestate.version) }
                row { ValueRow("Progress", updatestate.progress) }
            }
            val phonechat = insights.phonechat
            CardSection("Phone chat") {
                row { Text(phonechat.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Id", phonechat.id) }
                row { ValueRow("Provider", phonechat.provider ?: "-") }
                row { ValueRow("Model", phonechat.model ?: "-") }
            }
            val state = insights.state
            CardSection("State") {
                row { Text(state.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Task", state.task) }
                row { ValueRow("Badges", state.badges.toString()) }
                row { ValueRow("Line", state.line) }
            }
            val launch = insights.launch
            CardSection("Launch") {
                row { Text(launch.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Path", launch.path) }
                row { ValueRow("Projects", launch.projects.toString()) }
                row { ValueRow("Rows", launch.rows.toString()) }
            }
            val diff = insights.diff
            CardSection("File diffs") {
                row { Text(diff.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Path", diff.path) }
                row { ValueRow("Added", diff.added.toString()) }
                row { ValueRow("Removed", diff.removed.toString()) }
            }
            val plan = insights.plan
            CardSection("Plan usage") {
                row { Text(plan.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Claude", plan.claude) }
                row { ValueRow("Codex", plan.codex) }
                row { ValueRow("Reset", plan.reset) }
            }
            val closed = insights.closed
            CardSection("Closed island") {
                row { Text(closed.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Claude", closed.claude) }
                row { ValueRow("Music", closed.music) }
                row { ValueRow("Width", closed.width.toString()) }
            }
            val anim = insights.anim
            CardSection("Animation") {
                row { Text(anim.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Curve", anim.curve) }
                row { ValueRow("Spring", anim.spring) }
                row { ValueRow("Line", anim.line) }
            }
            val spotify = insights.spotify
            CardSection("Spotify") {
                row { Text(spotify.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Track", spotify.track) }
                row { ValueRow("Position", spotify.position) }
                row { ValueRow("Progress", spotify.progress) }
            }
            val mochidesktop = insights.mochidesktop
            CardSection("Mochi desktop") {
                row { Text(mochidesktop.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Gaze", mochidesktop.gaze) }
                row { ValueRow("Alert", mochidesktop.alert.toString()) }
                row { ValueRow("Line", mochidesktop.line) }
            }
            val whatsnew = insights.whatsnew
            CardSection("What's new") {
                row { Text(whatsnew.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Version", whatsnew.version) }
                row { ValueRow("Title", whatsnew.title) }
                row { ValueRow("Items", whatsnew.items.toString()) }
            }
            val recap = insights.recap
            CardSection("Weekly recap") {
                row { Text(recap.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Monday", recap.monday) }
                row { ValueRow("Duration", recap.duration) }
                row { ValueRow("Range", recap.range) }
            }
            val islandlayout = insights.islandlayout
            CardSection("Island layout") {
                row { Text(islandlayout.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Panel", islandlayout.panel) }
                row { ValueRow("Glow", islandlayout.glow) }
                row { ValueRow("Corner", islandlayout.corner.toString()) }
            }
            val coucoushortcuts = insights.coucoushortcuts
            CardSection("Shortcuts") {
                row { Text(coucoushortcuts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", coucoushortcuts.keys) }
                row { ValueRow("Recorded", coucoushortcuts.recorded) }
                row { ValueRow("Action", coucoushortcuts.action) }
            }
            val pills = insights.pills
            CardSection("Pills") {
                row { Text(pills.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Main", pills.main) }
                row { ValueRow("Available", pills.available.toString()) }
                row { ValueRow("Declared", pills.declared.toString()) }
            }
            val coucoumail = insights.coucoumail
            CardSection("Mail") {
                row { Text(coucoumail.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Name", coucoumail.name) }
                row { ValueRow("Rule", coucoumail.rule) }
                row { ValueRow("Reason", coucoumail.reason) }
            }
            val whatsapp = insights.whatsapp
            CardSection("WhatsApp") {
                row { Text(whatsapp.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Preview", whatsapp.preview) }
                row { ValueRow("Ago", whatsapp.ago) }
                row { ValueRow("Line", whatsapp.line) }
            }
            val aurora = insights.aurora
            CardSection("Aurora background") {
                row { Text(aurora.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Ground", aurora.ground) }
                row { ValueRow("Brightness", aurora.brightness) }
                row { ValueRow("Variable", aurora.fieldVar) }
            }
            val github = insights.github
            CardSection("GitHub") {
                row { Text(github.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("PRs", github.prs) }
                row { ValueRow("CI", github.ci.value) }
                row { ValueRow("Label", github.label) }
            }
            val notices = insights.notices
            CardSection("Notices") {
                row { Text(notices.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Text", notices.text) }
                row { ValueRow("Publish", notices.publish.toString()) }
                row { ValueRow("Priority", notices.priority.toString()) }
            }
            val replypolicy = insights.replypolicy
            CardSection("Reply policy") {
                row { Text(replypolicy.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Verdict", replypolicy.verdict) }
                row { ValueRow("Visible", replypolicy.visible) }
                row { ValueRow("Reason", replypolicy.reason) }
            }
            val media = insights.media
            CardSection("Media") {
                row { Text(media.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Stickers", media.stickers) }
                row { ValueRow("Rating", media.rating) }
                row { ValueRow("Line", media.line) }
            }
            val mail = insights.mail
            CardSection("Mail") {
                row { Text(mail.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Choice", mail.choice) }
                row { ValueRow("Level", mail.level) }
                row { ValueRow("Cap", mail.cap.toString()) }
            }
            val toollabels = insights.toollabels
            CardSection("Tool labels") {
                row { Text(toollabels.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Key", toollabels.key) }
                row { ValueRow("App", toollabels.app ?: "—") }
                row { ValueRow("Label", toollabels.label ?: "—") }
            }
            val contextblocks = insights.contextblocks
            CardSection("Context blocks") {
                row { Text(contextblocks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Blocks", contextblocks.blocks.toString()) }
                row { ValueRow("Turns", contextblocks.turns.toString()) }
                row { ValueRow("No reply", contextblocks.noReply.toString()) }
            }
            val work = insights.work
            CardSection("Work") {
                row { Text(work.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Calls", work.calls.toString()) }
                row { ValueRow("Duration", work.duration) }
                row { ValueRow("State", work.state) }
            }
            val channelaccess = insights.channelaccess
            CardSection("Channel access") {
                row { Text(channelaccess.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Summary", channelaccess.summaryLine) }
                row { ValueRow("Approved", channelaccess.approved.toString()) }
                row { ValueRow("Provider", channelaccess.provider) }
            }
            val layout = insights.layout
            CardSection("Layout") {
                row { Text(layout.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Panes", layout.panes.toString()) }
                row { ValueRow("Active", layout.active) }
                row { ValueRow("Orientation", layout.orientation) }
            }
            val draftstash = insights.draftstash
            CardSection("Draft stash") {
                row { Text(draftstash.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Entries", draftstash.entries.toString()) }
                row { ValueRow("Title", draftstash.title) }
                row { ValueRow("Stamp", draftstash.stamp.toString()) }
            }
            val service = insights.service
            CardSection("Service") {
                row { Text(service.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Unit", service.unit) }
                row { ValueRow("Drift", service.drift.toString()) }
                row { ValueRow("Running", service.running) }
            }
            val plugins = insights.plugins
            CardSection("Plugins") {
                row { Text(plugins.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Root", plugins.root) }
                row { ValueRow("API version", plugins.apiVersion) }
                row { ValueRow("Compatible", plugins.compatible.toString()) }
            }
            val csiterm = insights.csiterm
            CardSection("Terminal sequences") {
                row { Text(csiterm.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Prefix", csiterm.prefix) }
                row { ValueRow("Cursor style", csiterm.cursorStyle) }
                row { ValueRow("Scroll", csiterm.scroll) }
            }
            val promptactions = insights.promptactions
            CardSection("Prompt actions") {
                row { Text(promptactions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Timeout", promptactions.timeout.toString()) }
                row { ValueRow("Surface", promptactions.surface ?: "—") }
                row { ValueRow("In flight", promptactions.inFlight.toString()) }
            }
            val botstore = insights.botstore
            CardSection("Bot store") {
                row { Text(botstore.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Valid", botstore.valid.toString()) }
                row { ValueRow("Folder", botstore.folder) }
                row { ValueRow("Deliverable", botstore.deliverable) }
            }
            val modelprefs = insights.modelprefs
            CardSection("Model preferences") {
                row { Text(modelprefs.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Default", modelprefs.modelDefault) }
                row { ValueRow("Chat", modelprefs.chat ?: "—") }
                row { ValueRow("Levels", modelprefs.levels.joinToString(" · ")) }
            }
            val router = insights.router
            CardSection("Router") {
                row { Text(router.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Selected", router.selected.joinToString(", ")) }
                row { ValueRow("Everyone", router.everyone.toString()) }
                row { ValueRow("Strategy", router.strategy) }
            }
            val cmdpolicy = insights.cmdpolicy
            CardSection("Command policy") {
                row { Text(cmdpolicy.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Verdict", cmdpolicy.verdict) }
                row { ValueRow("Denied", cmdpolicy.denied.toString()) }
                row { ValueRow("Read only", cmdpolicy.readOnly.toString()) }
            }
            val missions = insights.missions
            CardSection("Missions") {
                row { Text(missions.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Cells", missions.cells.joinToString(" · ")) }
                row { ValueRow("Span", missions.span) }
                row { ValueRow("Open", missions.open.toString()) }
            }
            val noai = insights.noai
            CardSection("No AI") {
                row { Text(noai.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", noai.state) }
                row { ValueRow("Brain", noai.brain) }
                row { ValueRow("Choices", noai.choices.toString()) }
            }
            val devices = insights.devices
            CardSection("Devices") {
                row { Text(devices.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("All", devices.all.toString()) }
                row { ValueRow("Look", devices.look) }
                row { ValueRow("Link", devices.link) }
            }
            val vault = insights.vault
            CardSection("Vault") {
                row { Text(vault.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Title", vault.title) }
                row { ValueRow("Policy", vault.policy) }
                row { ValueRow("Last 4", vault.card.last4) }
            }
            val toolreplay = insights.toolreplay
            CardSection("Tool replay") {
                row { Text(toolreplay.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kept", toolreplay.kept.toString()) }
                row { ValueRow("Replay", toolreplay.replay.toString()) }
                row { ValueRow("Outcome", toolreplay.outcome) }
            }
            val secretcleanup = insights.secretcleanup
            CardSection("Secret cleanup") {
                row { Text(secretcleanup.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Kind", secretcleanup.kind) }
                row { ValueRow("Retry due", secretcleanup.retryDue.toString()) }
                row { ValueRow("Backup due", secretcleanup.backupDue.toString()) }
            }
            val avatar = insights.avatar
            CardSection("Avatar") {
                row { Text(avatar.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Hex", avatar.hex) }
                row { ValueRow("Eye", avatar.eye) }
                row { ValueRow("Contrast", avatar.contrast) }
            }
            val providers = insights.providers
            CardSection("Providers") {
                row { Text(providers.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Keys", providers.keys.toString()) }
                row { ValueRow("Usable models", providers.usable.toString()) }
                row { ValueRow("Guess", providers.guess) }
            }
            val plans = insights.plans
            CardSection("Coding plans") {
                row { Text(plans.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Provider plan", plans.providerPlan ?: "—") }
                row { ValueRow("Choice", plans.choice) }
                row { ValueRow("Key plan", plans.keyPlan.toString()) }
            }
            val accounts = insights.accounts
            CardSection("Accounts") {
                row { Text(accounts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", accounts.state) }
                row { ValueRow("Action", accounts.action) }
                row { ValueRow("Title", accounts.title) }
            }
            val engine = insights.engine
            CardSection("Engine") {
                row { Text(engine.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Engine", engine.engine) }
                row { ValueRow("State", engine.state) }
                row { ValueRow("Line", engine.line) }
            }
            val brainpicker = insights.brainpicker
            CardSection("Brain picker") {
                row { Text(brainpicker.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Groups", brainpicker.groups.joinToString(", ")) }
                row { ValueRow("Free", brainpicker.free.toString()) }
                row { ValueRow("Keywords", brainpicker.keywords) }
            }
            val approvalrules = insights.approvalrules
            CardSection("Approval rules") {
                row { Text(approvalrules.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Tool", approvalrules.tool) }
                row { ValueRow("SQL read", approvalrules.sqlRead.toString()) }
                row { ValueRow("Rules", approvalrules.rules.toString()) }
            }
            val iteration = insights.iteration
            CardSection("Iteration") {
                row { Text(iteration.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Ghosts", iteration.ghosts.toString()) }
                row { ValueRow("Tools", iteration.tools.toString()) }
                row { ValueRow("Restart", iteration.restartLabel) }
            }
            val rrule = insights.rrule
            CardSection("Recurrence") {
                row { Text(rrule.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Cron", rrule.cron ?: "—") }
                row { ValueRow("Weekdays", rrule.weekdays.joinToString(", ")) }
                row { ValueRow("Timezone", rrule.timezone) }
            }
            val autofill = insights.autofill
            CardSection("Autofill") {
                row { Text(autofill.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("OTP", autofill.otp.toString()) }
                row { ValueRow("Checkout", autofill.checkout.toString()) }
                row { ValueRow("Best", autofill.best) }
            }
            val verify = insights.verify
            CardSection("Verification") {
                row { Text(verify.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Evidence", verify.evidence) }
                row { ValueRow("Paths", verify.paths.toString()) }
                row { ValueRow("Action", verify.nudgeLabel) }
            }
            val contextpin = insights.contextpin
            CardSection("Window pin") {
                row { Text(contextpin.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Marker", contextpin.marker) }
                row { ValueRow("Pinned", contextpin.pinned.toString()) }
                row { ValueRow("Ratio", "${contextpin.ratio}%") }
            }
            val mdtables = insights.mdtables
            CardSection("Markdown tables") {
                row { Text(mdtables.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Rows", mdtables.rows.toString()) }
                row { ValueRow("Layout", mdtables.layout) }
                row { ValueRow("Aligned", mdtables.aligned.toString()) }
            }
            val contextselect = insights.contextselect
            CardSection("Context budget") {
                row { Text(contextselect.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Available", contextselect.available.toString()) }
                row { ValueRow("Kept", contextselect.kept.toString()) }
                row { ValueRow("Cache", contextselect.cache) }
            }
            val picker = insights.picker
            CardSection("Usage picker") {
                row { Text(picker.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(picker.bar, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Used", picker.used) }
                row { ValueRow("Resets", picker.resets) }
            }
            val palette = insights.palette
            CardSection("Command palette") {
                row { Text(palette.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Command", palette.command) }
                row { ValueRow("Results", palette.results.toString()) }
            }
            val shortcuts = insights.shortcuts
            CardSection("Shortcuts") {
                row { Text(shortcuts.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Modifier", shortcuts.modifier) }
                row { ValueRow("Quote", shortcuts.quote) }
                row { ValueRow("Command menu", shortcuts.commandMenu ?: "—") }
            }
            val evalextra = insights.evalextra
            CardSection("Eval metrics") {
                row { Text(evalextra.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Median", evalextra.median.toString()) }
                row { ValueRow("Over 1k", evalextra.over1k.toString()) }
            }
            val connextra = insights.connextra
            CardSection("Connections extra") {
                row { Text(connextra.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Channels", connextra.channels.joinToString(", ")) }
                row { ValueRow("Selected", connextra.selected.toString()) }
            }
            val searchextra = insights.searchextra
            CardSection("Ranked search") {
                row { Text(searchextra.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Query", searchextra.query) }
                row { ValueRow("Matched", searchextra.matched.toString()) }
                row { ValueRow("Sort", searchextra.sort) }
            }
            val memoryctx = insights.memoryctx
            CardSection("Memory context") {
                row { Text(memoryctx.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(memoryctx.preview, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Notes", memoryctx.notes.toString()) }
                row { ValueRow("Hidden", memoryctx.hidden.toString()) }
            }
            val apierror = insights.apierror
            CardSection("API errors") {
                row { Text(apierror.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(apierror.preview, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Class", apierror.classLabel) }
                row { ValueRow("Retryable", apierror.retryable.toString()) }
            }
            val history = insights.history
            CardSection("History") {
                row { Text(history.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(history.preview, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Commentary", history.commentary.toString()) }
                row { ValueRow("Withheld", history.withheld.toString()) }
            }
            val review = insights.review
            CardSection("Review queue") {
                row { Text(review.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Mode", review.mode) }
                row { ValueRow("Queued", review.queued.toString()) }
                row { ValueRow("Dispatchable", review.dispatchable.size.toString()) }
            }
            val blueprint = insights.blueprint
            CardSection("Blueprint") {
                row { Text(blueprint.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Cron", blueprint.cron) }
                row { ValueRow("Schedule", blueprint.schedule) }
                row { ValueRow("Command", blueprint.slash) }
            }
            val stream = insights.stream
            CardSection("Stream") {
                row { Text(stream.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Held", stream.held.toString()) }
                row { ValueRow("Consumers", stream.consumers.toString()) }
                row { ValueRow("Chunks", stream.chunks.toString()) }
            }
            val i18n = insights.i18n
            CardSection("Locale") {
                row { Text(i18n.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Intl", i18n.intl) }
                row { ValueRow("Week starts", i18n.weekLabel) }
                row { ValueRow("Plural", i18n.plural) }
            }
            val quota = insights.quota
            CardSection("Quota") {
                row { Text(quota.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Status", quota.status) }
                row { ValueRow("Remaining", "${quota.remaining}%") }
                row { ValueRow("Resets", quota.resetPhrase) }
            }
            val appearance = insights.appearance
            CardSection("Appearance") {
                row { Text(appearance.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Appearance", appearance.appearance) }
                row { ValueRow("Accent", appearance.accent) }
                row { ValueRow("Body size", appearance.bodySize.toString()) }
            }
            val connstate = insights.connstate
            CardSection("Connections") {
                row { Text(connstate.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", connstate.state) }
                row { ValueRow("Connected", connstate.connected.toString()) }
            }
            val evalResult = insights.eval
            CardSection("Evaluation") {
                row { Text(evalResult.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Verdict", evalResult.verdict) }
                row { ValueRow("Score", evalResult.score.toString()) }
            }
            val search = insights.search
            CardSection("Search") {
                row { Text(search.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Query", search.query) }
                row { ValueRow("Hits", search.hits.toString()) }
            }
            val mailtext = insights.mailtext
            CardSection("Mail & data") {
                row { Text(mailtext.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Address", mailtext.address) }
                row { ValueRow("Rows", mailtext.rows.toString()) }
                row { ValueRow("Keys", mailtext.keys.toString()) }
            }
            val notify = insights.notify
            CardSection("Notifications") {
                row { Text(notify.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", notify.state) }
                row { ValueRow("Diagnostic", notify.diagnostic.toString()) }
                row { ValueRow("Failed", notify.failed.toString()) }
            }
            val markdown = insights.markdown
            CardSection("Markdown") {
                row { Text(markdown.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(markdown.preview, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Blocks", markdown.blocks.toString()) }
                row { ValueRow("Mentions", markdown.mentions.toString()) }
            }
            val localfmt = insights.localfmt
            CardSection("Local format") {
                row { Text(localfmt.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Clock", localfmt.clock) }
                row { ValueRow("Weekday", localfmt.weekday) }
                row { ValueRow("Tokens", localfmt.tokens) }
                row { ValueRow("Budget", localfmt.budget) }
            }
            val textfmt = insights.textfmt
            CardSection("Text hygiene") {
                row { Text(textfmt.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Handle", textfmt.handle) }
                row { ValueRow("Invalid", textfmt.invalidEmails.toString()) }
                row { ValueRow("Hidden", textfmt.hidden.toString()) }
            }
            val agenteschat = insights.agenteschat
            CardSection("Context budget") {
                row { Text(agenteschat.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Window", agenteschat.window) }
                row { ValueRow("Mode", agenteschat.auto) }
            }
            val openbot = insights.openbot
            CardSection("Run model") {
                row { Text(openbot.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Effort", openbot.effort) }
                row { ValueRow("Route", openbot.route) }
            }
            val opendots = insights.opendots
            CardSection("Learning") {
                row { Text(opendots.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Container", opendots.container) }
                row { ValueRow("Internal", opendots.internal.toString()) }
            }
            val context = insights.context
            CardSection("Context window") {
                row { Text(context.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Page states", context.page) }
                row { ValueRow("Screenshots", context.screenshots) }
                row { Text(context.pageNote, style = Type.caption, color = Palette.tertiary) }
            }
            val liveness = insights.liveness
            CardSection("Liveness") {
                row { Text(liveness.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("State", liveness.state) }
                row { ValueRow("Delivery", liveness.outcome) }
            }
            val dictation = insights.dictation
            CardSection("Voice dictation") {
                row { Text(dictation.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Engine", dictation.engine) }
                row { ValueRow("Model", dictation.model) }
                row { ValueRow("Language", dictation.language) }
            }
            val access = insights.access
            CardSection("Public access") {
                row { Text(access.mode, style = Type.subheadline.semibold, color = Palette.text) }
                row { ValueRow("Routing", access.routing) }
                for (item in access.collections) row {
                    Text(item.name, style = Type.caption, color = if (item.valid) Palette.text else Palette.danger)
                }
            }
            val blocks = insights.blocks
            CardSection("Last message") {
                row { Text(blocks.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(blocks.origin, style = Type.caption, color = Palette.tertiary) }
                for (item in blocks.blocks) row {
                    Text("${if (item.says) "Ã¢â€”Â" else "Ã¢â€”â€¹"} ${item.text}", style = Type.caption, color = Palette.secondary)
                }
            }
            val directory = insights.directory
            CardSection("Directory") {
                row { Text(directory.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(directory.bar, style = Type.caption, color = Palette.accent) }
                row { ValueRow("Integrations", directory.integrations.size.toString()) }
                for (item in directory.integrations) row {
                    Text("${item.name} Ã‚Â· ${item.header}", style = Type.caption, color = Palette.secondary)
                }
            }
            val prompts = insights.prompts
            CardSection("Prompt style") {
                row { Text(prompts.model, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(prompts.price, style = Type.caption, color = Palette.secondary) }
                row { Text("${prompts.context} Ã‚Â· ${prompts.zone} Ã‚Â· ${prompts.length}", style = Type.caption, color = Palette.tertiary) }
                for (line in prompts.lines) row {
                    Text(line, style = Type.caption, color = Palette.secondary)
                }
            }
            val fresh = insights.fresh
            CardSection("Latest from bdots") {
                row { Text(fresh.agent, style = Type.subheadline.semibold, color = Palette.text) }
                for (row in fresh.summary) row {
                    Text("${row.key}: ${row.value}", style = Type.caption, color = Palette.secondary)
                }
                row { Text("${fresh.titles.exec} Ã‚Â· ${fresh.titles.write}", style = Type.caption, color = Palette.tertiary) }
            }
            val agent = insights.agent
            CardSection("Agent profile") {
                row { Text(agent.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(agent.headline, style = Type.caption, color = Palette.secondary) }
                for (item in agent.lines) row {
                    Text("${if (item.set) "Ã¢â€”Â" else "Ã¢â€”â€¹"} ${item.label}: ${item.detail}",
                        style = Type.caption, color = if (item.set) Palette.text else Palette.secondary)
                }
            }
            val conversation = insights.conversation
            CardSection("Conversation") {
                row { Text(conversation.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(conversation.line, style = Type.caption, color = Palette.secondary) }
                for (kind in conversation.kinds) row {
                    Text("${kind.label}  ${kind.bar}  ${kind.count}", style = Type.caption, color = Palette.tertiary)
                }
            }
            val failures = insights.failures
            if (failures.total != "0") CardSection("Recent failures") {
                row { Text(failures.headline, style = Type.subheadline.semibold, color = Palette.text) }
                for (cat in failures.categories) row {
                    Text("${cat.kind}  ${cat.bar}  ${cat.count}", style = Type.caption, color = Palette.tertiary)
                }
                for (item in failures.items) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(item.name, style = Type.caption, color = Palette.text)
                        Text("${item.reason} Ã‚Â· ${item.age}", style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val approvals = insights.approvals
            CardSection("Approvals") {
                row { Text(approvals.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(approvals.bar, style = Type.caption, color = Palette.accent) }
                for (item in approvals.items) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(item.title, style = Type.caption, color = Palette.text)
                        Text("${item.detail} Ã‚Â· ${item.age}", style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val zones = insights.timezone
            CardSection("Time zones") {
                row { Text(zones.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text("This computer: ${zones.local}", style = Type.caption, color = Palette.secondary) }
                for (zone in zones.all) row {
                    Text("${zone.label}  ${zone.bar}  ${zone.count}", style = Type.caption, color = Palette.tertiary)
                }
            }
            val digest = insights.digest
            CardSection("At a glance") {
                row { Text(digest.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(digest.headline, style = Type.caption, color = Palette.secondary) }
                row { Text(digest.oneLine, style = Type.caption, color = Palette.tertiary) }
                for (item in digest.stats) row {
                    Text("${item.label}: ${item.value}", style = Type.caption, color = Palette.secondary)
                }
            }
            val advice = insights.advice
            CardSection("Suggestions") {
                row { Text(advice.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(advice.headline, style = Type.caption, color = Palette.secondary) }
                for (item in advice.items) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text("${item.priorityLabel}: ${item.title}", style = Type.caption, color = Palette.secondary)
                        Text(item.detail, style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val session = insights.session
            CardSection("Session") {
                row { Text(session.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(session.headline, style = Type.caption, color = Palette.secondary) }
                row { Text(session.bar, style = Type.caption, color = Palette.accent) }
                row { ValueRow("Unread", session.unread) }
                for (item in session.lines) row {
                    Text("${if (item.ok) "Ã¢â€”Â" else "Ã¢â€”â€¹"} ${item.label}: ${item.detail}",
                        style = Type.caption, color = if (item.ok) Palette.text else Palette.secondary)
                }
            }
            val workspace = insights.workspace
            CardSection("Workspace") {
                row { Text(workspace.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(workspace.headline, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Folder", workspace.folder) }
                for (item in workspace.lines) row {
                    Text("${if (item.set) "Ã¢â€”Â" else "Ã¢â€”â€¹"} ${item.label}: ${item.detail}",
                        style = Type.caption, color = if (item.set) Palette.text else Palette.secondary)
                }
            }
            val memory = insights.memory
            CardSection("Memory") {
                row { Text(memory.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(memory.headline, style = Type.caption, color = Palette.secondary) }
                row { Text("Shared notes: ${memory.shared}", style = Type.caption, color = Palette.secondary) }
                row { Text(memory.sharedDetail, style = Type.caption, color = Palette.tertiary) }
                for (item in memory.lines) row {
                    Text("${if (item.on) "Ã¢â€”Â" else "Ã¢â€”â€¹"} ${item.title}: ${item.detail}",
                        style = Type.caption, color = if (item.on) Palette.text else Palette.secondary)
                }
            }
            val tuning = insights.tuning
            CardSection("Model tuning") {
                row { Text(tuning.effort, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(tuning.headline, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Options", tuning.count) }
                for (opt in tuning.options) row {
                    Text("${opt.title}: ${opt.value}", style = Type.caption, color = Palette.secondary)
                }
            }
            val connectors = insights.connectors
            CardSection("Connected accounts") {
                row { Text(connectors.headline, style = Type.subheadline.semibold, color = Palette.text) }
                for (cat in connectors.categories) row {
                    Text("${cat.kind}  ${cat.bar}  ${cat.count}", style = Type.caption, color = Palette.tertiary)
                }
                for (item in connectors.connectors) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(item.name, style = Type.caption, color = Palette.text)
                        Text(item.detail, style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val identity = insights.identity
            CardSection("Identity") {
                row { Text(identity.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text("Roster: ${identity.band}   Section: ${identity.section}   Rank: ${identity.rank}",
                    style = Type.caption, color = Palette.secondary) }
                row { Text("${identity.color} Ãƒâ€šÃ‚Â· ${identity.shape} Ãƒâ€šÃ‚Â· ${identity.look}", style = Type.caption, color = Palette.tertiary) }
                for (trait in identity.traits) row {
                    Text("${if (trait.on) "ÃƒÂ¢Ã¢â‚¬â€Ã‚Â" else "ÃƒÂ¢Ã¢â‚¬â€Ã¢â‚¬Â¹"} ${trait.label}: ${trait.detail}",
                        style = Type.caption, color = if (trait.on) Palette.text else Palette.secondary)
                }
            }
            val resilience = insights.resilience
            CardSection("Resilience") {
                row { Text(resilience.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(resilience.bar, style = Type.caption, color = Palette.accent) }
                row { Text(resilience.headline, style = Type.caption, color = Palette.secondary) }
                if (resilience.switches.isNotEmpty()) row {
                    Text(resilience.switches.joinToString("  ") { "${if (it.on) "ÃƒÂ¢Ã¢â‚¬â€Ã‚Â" else "ÃƒÂ¢Ã¢â‚¬â€Ã¢â‚¬Â¹"} ${it.label}" },
                        style = Type.caption, color = Palette.tertiary)
                }
                for (fb in resilience.fallbacks) row {
                    Text(fb.label, style = Type.caption, color = Palette.text)
                }
            }
            val trust = insights.trust
            CardSection("Trust") {
                row { Text(trust.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(trust.headline, style = Type.caption, color = Palette.secondary) }
                row { Text("Approval: ${trust.modeLabel}", style = Type.caption, color = Palette.secondary) }
                row { Text(trust.modeDetail, style = Type.caption, color = Palette.tertiary) }
                for (rule in trust.rules) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text("${rule.decision}: ${rule.pattern}", style = Type.caption, color = Palette.text)
                        if (rule.kind.isNotBlank()) Text(rule.kind, style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val library = insights.library
            CardSection("Skill library") {
                row { Text(library.headline, style = Type.subheadline.semibold, color = Palette.text) }
                for (kind in library.kinds) row {
                    Text("${kind.kind}  ${kind.bar}  ${kind.count}", style = Type.caption, color = Palette.tertiary)
                }
                for (skill in library.skills.take(8)) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(skill.name, style = Type.caption, color = Palette.text)
                        Text(skill.detail, style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            val schedule = insights.routineSummary
            CardSection("Schedule") {
                row { Text(schedule.headline, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(schedule.bar, style = Type.caption, color = Palette.accent) }
                row { Text("Active: ${schedule.active}   Paused: ${schedule.paused}   ${schedule.mix}",
                    style = Type.caption, color = Palette.secondary) }
                for (item in schedule.soonest) row {
                    Text("${if (item.enabled) "ÃƒÂ¢Ã¢â‚¬â€Ã‚Â" else "ÃƒÂ¢Ã¢â‚¬â€Ã¢â‚¬Â¹"} ${item.name} Ãƒâ€šÃ‚Â· ${item.trigger}${if (item.nextIn.isNotBlank()) " Ãƒâ€šÃ‚Â· ${item.nextIn}" else ""}",
                        style = Type.caption, color = Palette.secondary)
                }
            }
            val week = insights.week
            CardSection("This week") {
                row { Text(week.verdict, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(week.headline, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Steps", week.totalLabel) }
                row { ValueRow("Trend", week.trend.label) }
                week.peak?.let { row { Text("Busiest: ${it.label} Ãƒâ€šÃ‚Â· ${it.count}", style = Type.caption, color = Palette.secondary) } }
                for (day in week.top) row {
                    Text("${day.label}  ${day.bar}  ${day.count}", style = Type.caption, color = Palette.tertiary)
                }
            }
            val profile = insights.profile
            CardSection("Capabilities") {
                row { Text(profile.bar, style = Type.caption, color = Palette.accent) }
                row { Text(profile.headline, style = Type.subheadline.semibold, color = Palette.text) }
                if (profile.nextUp.isNotEmpty()) row {
                    Text("Next up: ${profile.nextUp.joinToString(" Ãƒâ€šÃ‚Â· ") { it.title }}",
                        style = Type.caption, color = Palette.secondary)
                }
                for (cap in profile.caps) row {
                    Text("${if (cap.enabled) "ÃƒÂ¢Ã¢â‚¬â€Ã‚Â" else "ÃƒÂ¢Ã¢â‚¬â€Ã¢â‚¬Â¹"} ${cap.title}: ${cap.detail}",
                        style = Type.caption, color = if (cap.enabled) Palette.text else Palette.secondary)
                }
            }
            val health = insights.health
            CardSection("Health") {
                row { Text(health.label, style = Type.subheadline.semibold, color = Palette.text) }
                row { Text(health.headline, style = Type.caption, color = Palette.secondary) }
                for (item in health.checks) row {
                    Text("${item.title}: ${item.detail}", style = Type.caption,
                        color = if (item.severity == "error") Palette.danger else Palette.secondary)
                }
            }
            val activity = insights.activity
            CardSection("Activity") {
                row { Text(activity.headline, style = Type.caption, color = Palette.secondary) }
                row { ValueRow("Steps", activity.steps.toString()) }
                if (activity.errors > 0) row {
                    Text("$activity.errors failed", style = Type.caption, color = Palette.danger)
                }
                if (activity.groups.isNotEmpty()) row {
                    Text(activity.groups.take(6).joinToString(" Ãƒâ€šÃ‚Â· ") { "${it.count} ${it.label}" },
                        style = Type.caption, color = Palette.secondary)
                }
                for (day in activity.days.takeLast(5)) row {
                    Text("${day.label}  ${"ÃƒÂ¢Ã¢â‚¬â€œÃ‚Â®".repeat(day.width.coerceAtLeast(1))}  ${day.count}",
                        style = Type.caption, color = Palette.tertiary)
                }
                for (step in activity.items.take(6)) row {
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(step.text, style = Type.caption,
                            color = if (step.status == "error") Palette.danger else Palette.text)
                        if (step.detail.isNotBlank()) Text(step.detail, style = Type.caption, color = Palette.tertiary)
                    }
                }
            }
            if (insights.recentWork.isNotEmpty()) CardSection("Recent work") {
                for (line in insights.recentWork) row {
                    Text(line, style = Type.caption, color = Palette.secondary)
                }
            }
            CardSection("Routines") {
                if (insights.routines.isEmpty()) row {
                    Text("No routines yet.", style = Type.body, color = Palette.secondary)
                }
                for (routine in insights.routines) {
                    row {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(routine.name, style = Type.subheadline.semibold, color = Palette.text)
                            if (!routine.enabled) Text("Paused", style = Type.caption, color = Palette.secondary)
                            if (routine.schedules.isNotEmpty()) Text(routine.schedules.joinToString(" Ãƒâ€šÃ‚Â· "), style = Type.caption, color = Palette.secondary)
                            routine.nextIn?.let { Text("Next in $it", style = Type.caption, color = Palette.tertiary) }
                        }
                    }
                }
            }
        }
    }
}
