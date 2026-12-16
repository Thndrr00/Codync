import { useEffect, useState } from 'react'
import type { BotInsights } from '@shared/bot-insights'
import { CardSection, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

/** The bot's routines, model and daily use, read from the host's `botInsights` method. */
export function BotInsightsCard({ botId }: { botId: string }) {
  const store = useStore()
  const tr = useTr()
  const [insights, setInsights] = useState<BotInsights | null>(null)
  const [error, setError] = useState(false)

  useEffect(() => {
    let live = true
    setInsights(null)
    setError(false)
    void (async () => {
      try {
        const answer = await (await store.ready()).call<BotInsights>('botInsights', { botId })
        if (live) setInsights(answer)
      } catch {
        if (live) setError(true)
      }
    })()
    return () => { live = false }
  }, [botId, store])

  if (error) return <CardSection title={tr('Insights')}><Text size="footnote" tone="secondary">{tr('Could not load insights.')}</Text></CardSection>
  if (!insights) return <CardSection title={tr('Insights')}><Text size="footnote" tone="secondary">{tr('Loading…')}</Text></CardSection>

  const { usage, skills, activity, health, profile, week, routineSummary, library, trust, resilience, identity, connectors, tuning, memory, workspace, session, advice, digest, timezone, approvals, failures, conversation, agent, fresh, prompts, directory, blocks, access, dictation, liveness, context, opendots, openbot, agenteschat, textfmt, localfmt, markdown, notify, mailtext, connstate, eval: evalResult, search, appearance, quota, i18n, stream, blueprint, review, history, apierror, memoryctx, searchextra, evalextra, connextra, shortcuts, palette, picker, contextselect, mdtables, contextpin, verify, autofill, rrule, iteration, approvalrules, brainpicker, engine, accounts, plans, providers, avatar, secretcleanup, toolreplay, vault, devices, noai, missions, cmdpolicy, router, modelprefs, botstore, promptactions, csiterm, plugins, service, draftstash, layout, channelaccess, work, contextblocks, toollabels, mail, media, replypolicy, notices, github, aurora, whatsapp, coucoumail, pills, coucoushortcuts, islandlayout, recap, whatsnew, mochidesktop, spotify, anim, closed, plan, diff, launch, state, phonechat, updatestate, settingssearch, fsm, hooks, islandagents, wardrobe, greeting, pillcolors, calendar, keycombos, uploadseq, subscriptions, sounds, frames, sharecard, recapphone, ticker, minibots, planpills, uploadcanvas, fonts, hubthemes, desktopframes, viewrules, flow, integrationcards, forgecard, whatsnewview, calendardetail, liveframes, appaccounts, mcpbridge, pcmaudio, authreturn, diffcard, cloudcache, ogg, mailplan, credit, analytics, cloudfiles, cloudpages, appsdir, devicelogin, mochigeometry, cloudexport, appupdate, updateresume, characters, agentinput, agentsetup, botscreens, backups, backupfile, botbundle, telegramshared, agentcursor, acpregistry, skilllibrary, filestore, planlimits, loginscopes, osnotices, phonepush, usagelogs, usagedb, usagesources, chatgoals, handoffs, todaydigest, docmake, worknotes, docsheets, sidethreads, slidelayout, docblocks, voicetext, msgsearch, agentprofiles, teachsteps, freeday, tailnet, powerlid, inputsteps, mcpremote, composio, computerrules, storage, groups, focusedwindow, agentupdates, directapps, pairgrants, outsideapi, linkedcomputer, screencontrol, windowrows, memoryembed, modelcatalog, globaldefaults, dictationflow, voicefollow, releasepick, focusclock, dictationkeys, pillsessions, dictationstats, dictationlanes, echofilter, mailtriage, islandplacement, focusdisplay, voicepick, linkadmission, linkprotocol, sessionboard, turnend, wakephrase, energyvad, transcriptlog, entityresolve, voiceintents, captionbox, questionqueue, approvalqueue, shortcutspecs, workstreak, claudehost, launchscript, settingsfile, contributions, pulseevents, phoneinstructions, notebuilder, stripebalance, nowplayingbar, clipboardpaste, inboxsweep, cryptoquotes, portfolio, spotlightindex, turnarchive, agentbackdrop, servicedetail, servicesnapshot, phonenotify, liveactivity, notesummary, notecorrect, flowhistory, cleanup, insightbars, flowsettings, dictionary, mochitroupe, pillframe, modeldownload, flowlanguages, voicemail, voicetopics, voiceanswer, voicesettings, turnsnapshot, voiceparse, voiceweb, whatsappgateway, whatsapprest, hubpages, phoneactions, chatpull, applinks, typescale, picturezoom, humancheck, messagereceipts, chatlook, wallpaper, canvascamera, sheetcamera, serverplaces, conversations, skyfield, canvasboard, livetalk, fileview, slidedeck, calendarpager, connectorgallery, vaultshelf, routineboard, settingsboard, chatrows, yousky, dashboardboard, videocontrols, issueboard, voicegesture, codesessions, screenviewport, memberinvites, dockplaces, reminders, wiki, constellation, accountform, colorpick, agentedit, dashboardkinds, teamboard, sheetedit, devicenotices, presence, docedit, liveroom, liveroutes, toolreview, chatpeek, waitingnow, authinvites, chatsarrange, teamlines, signinsteps, pickersections, missiontrack, pixelstrips, importphone, taskmanager, approvalcard, artifacts, liveblocks, fencedblocks, billingplans, appshell, chatnotices, storagescopes, chatreach, chatcomposer, usagelimits, approvalwords, errorfacts, machinesetup, listslimits, auditrows, skilllinks, computerentry, clientvitals, accesslevels, appclients, agentwork, agentowners, approvalreview, machineoutages, routineview, deletion, computerqueue, agentbrain, longwork, righthand, onboarding, rolesmatrix, audience, timeline, threadranges, voicenotes, quotepassages, channelrefs, linkpills, msgmarks, consultations, chartspec, choicecards, recents, msglength, scopegroups, guards, tablecells, msrefs, retries } = insights
  const toneOf = (tone: string): 'text' | 'secondary' | 'tertiary' | 'danger' | 'attention' | 'accent' | 'added' | 'removed' => {
    if (tone === 'danger' || tone === 'error') return 'danger'
    if (tone === 'accent') return 'accent'
    if (tone === 'good') return 'added'
    if (tone === 'warn') return 'attention'
    if (tone === 'tertiary') return 'tertiary'
    return 'secondary'
  }
  return (
    <VStack gap={12}>
      <CardSection title={tr('Input steps')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(inputsteps.tone)}>{inputsteps.headline}</Text>
        <ValueRow label={tr('Steps')}>{String(inputsteps.steps)}</ValueRow>
        <ValueRow label={tr('Typed')}>{inputsteps.typed}</ValueRow>
        <ValueRow label={tr('Clicks')}>{String(inputsteps.count)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Remote MCP')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mcpremote.tone)}>{mcpremote.headline}</Text>
        <ValueRow label={tr('Servers')}>{String(mcpremote.servers)}</ValueRow>
        <ValueRow label={tr('Tools')}>{String(mcpremote.tools)}</ValueRow>
        <ValueRow label={tr('Signed in')}>{String(mcpremote.signedIn)}</ValueRow>
        <ValueRow label={tr('Secure')}>{mcpremote.secure ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Composio')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(composio.tone)}>{composio.headline}</Text>
        <ValueRow label={tr('Signed in')}>{composio.signedIn ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Tools')}>{String(composio.tools)}</ValueRow>
        <ValueRow label={tr('Answer')}>{composio.failed ? tr('Error') : composio.text}</ValueRow>
      </CardSection>

      <CardSection title={tr('Computer use')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(computerrules.tone)}>{computerrules.headline}</Text>
        <ValueRow label={tr('Window actions')}>{String(computerrules.actions)}</ValueRow>
        <ValueRow label={tr('Browsers')}>{String(computerrules.browsers)}</ValueRow>
        <ValueRow label={tr('App')}>{computerrules.app}</ValueRow>
        <ValueRow label={tr('Last step')}>{computerrules.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Storage')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(storage.tone)}>{storage.headline}</Text>
        <ValueRow label={tr('Freed')}>{storage.freed}</ValueRow>
        <ValueRow label={tr('Old files')}>{String(storage.stale)}</ValueRow>
        <ValueRow label={tr('Sweep')}>{storage.sweep}</ValueRow>
        <ValueRow label={tr('Cleaned')}>{storage.cleaned}</ValueRow>
      </CardSection>

      <CardSection title={tr('Group room')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(groups.tone)}>{groups.headline}</Text>
        <ValueRow label={tr('Members')}>{String(groups.members)}</ValueRow>
        <ValueRow label={tr('Lead')}>{groups.lead}</ValueRow>
        <ValueRow label={tr('Mentions')}>{String(groups.mentions)}</ValueRow>
        <ValueRow label={tr('Paused')}>{groups.paused ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Window in front')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(focusedwindow.tone)}>{focusedwindow.headline}</Text>
        <ValueRow label={tr('App')}>{focusedwindow.app || '-'}</ValueRow>
        <ValueRow label={tr('Title')}>{focusedwindow.title || '-'}</ValueRow>
        <ValueRow label={tr('Own window')}>{focusedwindow.own ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent updates')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentupdates.tone)}>{agentupdates.headline}</Text>
        <ValueRow label={tr('Current')}>{agentupdates.current}</ValueRow>
        <ValueRow label={tr('Latest')}>{agentupdates.latest}</ValueRow>
        <ValueRow label={tr('Installed via')}>{agentupdates.kind}</ValueRow>
        <ValueRow label={tr('Updates with')}>{agentupdates.via}</ValueRow>
      </CardSection>

      <CardSection title={tr('App servers')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(directapps.tone)}>{directapps.headline}</Text>
        <ValueRow label={tr('Apps')}>{String(directapps.apps)}</ValueRow>
        <ValueRow label={tr('No sign-in')}>{String(directapps.open)}</ValueRow>
        <ValueRow label={tr('Best tool')}>{directapps.best || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pairing grants')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pairgrants.tone)}>{pairgrants.headline}</Text>
        <ValueRow label={tr('Kept')}>{`${pairgrants.kept} / ${pairgrants.cap}`}</ValueRow>
        <ValueRow label={tr('Full')}>{`${pairgrants.full}%`}</ValueRow>
        <ValueRow label={tr('Next to run out')}>{pairgrants.soonest || '-'}</ValueRow>
        <ValueRow label={tr('Left')}>{pairgrants.left}</ValueRow>
      </CardSection>

      <CardSection title={tr('Outside API')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(outsideapi.tone)}>{outsideapi.headline}</Text>
        <ValueRow label={tr('Keys')}>{String(outsideapi.keys)}</ValueRow>
        <ValueRow label={tr('Hint')}>{outsideapi.hint || '-'}</ValueRow>
        <ValueRow label={tr('MCP')}>{outsideapi.mcp ? tr('On') : tr('Off')}</ValueRow>
        <ValueRow label={tr('Address')}>{outsideapi.url}</ValueRow>
      </CardSection>

      <CardSection title={tr('Linked computer')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(linkedcomputer.tone)}>{linkedcomputer.headline}</Text>
        <ValueRow label={tr('Linked')}>{linkedcomputer.linked ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Computer')}>{linkedcomputer.name || '-'}</ValueRow>
        <ValueRow label={tr('Allowed')}>{String(linkedcomputer.allowed)}</ValueRow>
        <ValueRow label={tr('Largest')}>{`${Math.round(linkedcomputer.max / 1048576)} MB`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Screen control')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(screencontrol.tone)}>{screencontrol.headline}</Text>
        <ValueRow label={tr('Held')}>{screencontrol.held ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Mine')}>{screencontrol.mine ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Via')}>{screencontrol.via}</ValueRow>
        <ValueRow label={tr('Idle limit')}>{`${Math.round(screencontrol.idle / 1000)} s`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Window rows')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(windowrows.tone)}>{windowrows.headline}</Text>
        <ValueRow label={tr('Rows')}>{String(windowrows.rows)}</ValueRow>
        <ValueRow label={tr('Known')}>{String(windowrows.known)}</ValueRow>
        <ValueRow label={tr('Changes')}>{String(windowrows.changes)}</ValueRow>
        <ValueRow label={tr('First line')}>{windowrows.line || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Memory vectors')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(memoryembed.tone)}>{memoryembed.headline}</Text>
        <ValueRow label={tr('Dimensions')}>{String(memoryembed.dims)}</ValueRow>
        <ValueRow label={tr('Tokens')}>{String(memoryembed.tokens)}</ValueRow>
        <ValueRow label={tr('Alike')}>{`${memoryembed.similarity}%`}</ValueRow>
        <ValueRow label={tr('Kind')}>{memoryembed.kind}</ValueRow>
      </CardSection>

      <CardSection title={tr('Model catalog')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(modelcatalog.tone)}>{modelcatalog.headline}</Text>
        <ValueRow label={tr('Models')}>{String(modelcatalog.models)}</ValueRow>
        <ValueRow label={tr('Default')}>{modelcatalog.defaultModel || '-'}</ValueRow>
        <ValueRow label={tr('Route')}>{modelcatalog.route}</ValueRow>
        <ValueRow label={tr('Read')}>{modelcatalog.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Global defaults')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(globaldefaults.tone)}>{globaldefaults.headline}</Text>
        <ValueRow label={tr('Follows')}>{globaldefaults.line}</ValueRow>
        <ValueRow label={tr('Fields')}>{String(globaldefaults.fields)}</ValueRow>
        <ValueRow label={tr('Kept')}>{String(globaldefaults.kept)}</ValueRow>
        <ValueRow label={tr('Own now')}>{String(globaldefaults.dropped)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation flow')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictationflow.tone)}>{dictationflow.headline}</Text>
        <ValueRow label={tr('Words')}>{String(dictationflow.words)}</ValueRow>
        <ValueRow label={tr('Rate')}>{`${dictationflow.rate} wpm`}</ValueRow>
        <ValueRow label={tr('Streak')}>{`${dictationflow.streak} d`}</ValueRow>
        <ValueRow label={tr('Snippets')}>{String(dictationflow.snippets)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice follow-ups')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicefollow.tone)}>{voicefollow.headline}</Text>
        <ValueRow label={tr('Last')}>{voicefollow.last || '-'}</ValueRow>
        <ValueRow label={tr('Undo')}>{voicefollow.reversible || '-'}</ValueRow>
        <ValueRow label={tr('Repeat')}>{voicefollow.repeat || '-'}</ValueRow>
        <ValueRow label={tr('Targets')}>{String(voicefollow.targets)}</ValueRow>
      </CardSection>

      <CardSection title={tr('App release')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(releasepick.tone)}>{releasepick.headline}</Text>
        <ValueRow label={tr('Running')}>{releasepick.current}</ValueRow>
        <ValueRow label={tr('Newest')}>{releasepick.version}</ValueRow>
        <ValueRow label={tr('Replaces itself')}>{releasepick.canReplace ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('From GitHub')}>{releasepick.host ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Focus clock')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(focusclock.tone)}>{focusclock.headline}</Text>
        <ValueRow label={tr('Phase')}>{focusclock.phase}</ValueRow>
        <ValueRow label={tr('Left')}>{focusclock.clock}</ValueRow>
        <ValueRow label={tr('Work')}>{`${focusclock.work} min`}</ValueRow>
        <ValueRow label={tr('Rest')}>{`${focusclock.rest} min`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation key')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictationkeys.tone)}>{dictationkeys.headline}</Text>
        <ValueRow label={tr('Phase')}>{dictationkeys.phase}</ValueRow>
        <ValueRow label={tr('Hold')}>{`${dictationkeys.hold.toFixed(2)} s`}</ValueRow>
        <ValueRow label={tr('Double tap')}>{`${dictationkeys.doubleTap.toFixed(2)} s`}</ValueRow>
        <ValueRow label={tr('Shortcut')}>{dictationkeys.problem}</ValueRow>
      </CardSection>

      <CardSection title={tr('Card sessions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pillsessions.tone)}>{pillsessions.headline}</Text>
        <ValueRow label={tr('Live')}>{String(pillsessions.live)}</ValueRow>
        <ValueRow label={tr('Working')}>{String(pillsessions.working)}</ValueRow>
        <ValueRow label={tr('Owner')}>{pillsessions.owner || '-'}</ValueRow>
        <ValueRow label={tr('Scope')}>{pillsessions.scope}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation stats')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictationstats.tone)}>{dictationstats.headline}</Text>
        <ValueRow label={tr('Period')}>{dictationstats.label}</ValueRow>
        <ValueRow label={tr('Words')}>{dictationstats.wordsText}</ValueRow>
        <ValueRow label={tr('Dictations')}>{String(dictationstats.dictations)}</ValueRow>
        <ValueRow label={tr('Saved')}>{dictationstats.saved}</ValueRow>
        <ValueRow label={tr('Top app')}>{dictationstats.topApp || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation languages')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictationlanes.tone)}>{dictationlanes.headline}</Text>
        <ValueRow label={tr('Listening')}>{String(dictationlanes.lanes)}</ValueRow>
        <ValueRow label={tr('Best')}>{dictationlanes.best || '-'}</ValueRow>
        <ValueRow label={tr('Sure')}>{`${Math.round(dictationlanes.confidence * 100)}%`}</ValueRow>
        <ValueRow label={tr('Automatic')}>{String(dictationlanes.automatic)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Echo filter')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(echofilter.tone)}>{echofilter.headline}</Text>
        <ValueRow label={tr('Kept')}>{String(echofilter.kept)}</ValueRow>
        <ValueRow label={tr('From speakers')}>{String(echofilter.removed)}</ValueRow>
        <ValueRow label={tr('Lag')}>{echofilter.lag == null ? '-' : `${echofilter.lag} frames`}</ValueRow>
        <ValueRow label={tr('Echo gain')}>{echofilter.gain == null ? '-' : echofilter.gain.toFixed(2)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mail triage')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mailtriage.tone)}>{mailtriage.headline}</Text>
        <ValueRow label={tr('Action')}>{mailtriage.action || '-'}</ValueRow>
        <ValueRow label={tr('Reason')}>{mailtriage.reason || '-'}</ValueRow>
        <ValueRow label={tr('VIP')}>{mailtriage.vip || '-'}</ValueRow>
        <ValueRow label={tr('Banned')}>{mailtriage.banned || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Island corner')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(islandplacement.tone)}>{islandplacement.headline}</Text>
        <ValueRow label={tr('Placement')}>{islandplacement.placement}</ValueRow>
        <ValueRow label={tr('Corner')}>{islandplacement.corner ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Pills')}>{String(islandplacement.pills)}</ValueRow>
        <ValueRow label={tr('Snap')}>{islandplacement.snap || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Focus pill')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(focusdisplay.tone)}>{focusdisplay.headline}</Text>
        <ValueRow label={tr('Pill')}>{focusdisplay.pill}</ValueRow>
        <ValueRow label={tr('Phase')}>{focusdisplay.phase}</ValueRow>
        <ValueRow label={tr('Elapsed')}>{`${focusdisplay.percent}%`}</ValueRow>
        <ValueRow label={tr('Paused')}>{focusdisplay.paused ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicepick.tone)}>{voicepick.headline}</Text>
        <ValueRow label={tr('Voice')}>{voicepick.voice || '-'}</ValueRow>
        <ValueRow label={tr('Gender')}>{voicepick.gender || '-'}</ValueRow>
        <ValueRow label={tr('Quality')}>{voicepick.quality}</ValueRow>
        <ValueRow label={tr('Installed')}>{String(voicepick.count)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Link slots')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(linkadmission.tone)}>{linkadmission.headline}</Text>
        <ValueRow label={tr('In use')}>{`${linkadmission.slots} / ${linkadmission.slots + linkadmission.free}`}</ValueRow>
        <ValueRow label={tr('Strangers')}>{`${linkadmission.strangers} / 4`}</ValueRow>
        <ValueRow label={tr('Known')}>{linkadmission.known}</ValueRow>
        <ValueRow label={tr('Pressure')}>{linkadmission.pressure}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pairing')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(linkprotocol.tone)}>{linkprotocol.headline}</Text>
        <ValueRow label={tr('Version')}>{`v${linkprotocol.version}`}</ValueRow>
        <ValueRow label={tr('Port')}>{String(linkprotocol.port)}</ValueRow>
        <ValueRow label={tr('Computer')}>{linkprotocol.instance}</ValueRow>
        <ValueRow label={tr('Shows as')}>{linkprotocol.txt?.fp || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Session board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sessionboard.tone)}>{sessionboard.headline}</Text>
        <ValueRow label={tr('Sessions')}>{String(sessionboard.sessions)}</ValueRow>
        <ValueRow label={tr('Waiting')}>{String(sessionboard.waiting)}</ValueRow>
        <ValueRow label={tr('Showing')}>{sessionboard.shown || '-'}</ValueRow>
        <ValueRow label={tr('Places')}>{sessionboard.places.join(' · ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Turn end')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(turnend.tone)}>{turnend.headline}</Text>
        <ValueRow label={tr('Silence')}>{turnend.label}</ValueRow>
        <ValueRow label={tr('Open')}>{turnend.extending ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Words')}>{String(turnend.words)}</ValueRow>
        <ValueRow label={tr('Ceiling')}>{`${turnend.ceiling} ms`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Wake phrase')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(wakephrase.tone)}>{wakephrase.headline}</Text>
        <ValueRow label={tr('Command')}>{wakephrase.command || '-'}</ValueRow>
        <ValueRow label={tr('Matched')}>{wakephrase.matched ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Heard')}>{String(wakephrase.repeats)}</ValueRow>
        <ValueRow label={tr('Starts at')}>{wakephrase.start === null ? '-' : String(wakephrase.start)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice activity')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(energyvad.tone)}>{energyvad.headline}</Text>
        <ValueRow label={tr('State')}>{energyvad.active ? tr('Listening') : tr('Quiet')}</ValueRow>
        <ValueRow label={tr('Level')}>{energyvad.power}</ValueRow>
        <ValueRow label={tr('Silence')}>{`${energyvad.silenceMs} ms`}</ValueRow>
        <ValueRow label={tr('Ceiling')}>{`${energyvad.activeLimit} frames`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Transcripts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(transcriptlog.tone)}>{transcriptlog.headline}</Text>
        <ValueRow label={tr('Newest')}>{transcriptlog.newest || '-'}</ValueRow>
        <ValueRow label={tr('Went to')}>{transcriptlog.label || '-'}</ValueRow>
        <ValueRow label={tr('Most common')}>{transcriptlog.common || '-'}</ValueRow>
        <ValueRow label={tr('Heard')}>{transcriptlog.age}</ValueRow>
      </CardSection>

      <CardSection title={tr('Name matching')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(entityresolve.tone)}>{entityresolve.headline}</Text>
        <ValueRow label={tr('Said')}>{entityresolve.query}</ValueRow>
        <ValueRow label={tr('Matched')}>{entityresolve.id || '-'}</ValueRow>
        <ValueRow label={tr('By')}>{entityresolve.aliasWord}</ValueRow>
        <ValueRow label={tr('Near names')}>{String(entityresolve.nearMatches.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice commands')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voiceintents.tone)}>{voiceintents.headline}</Text>
        <ValueRow label={tr('Kind')}>{voiceintents.kind}</ValueRow>
        <ValueRow label={tr('Complete')}>{voiceintents.complete ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Undo')}>{voiceintents.inverse || '-'}</ValueRow>
        <ValueRow label={tr('Asks')}>{voiceintents.question || '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Caption')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(captionbox.tone)}>{captionbox.headline}</Text>
        <ValueRow label={tr('Heard')}>{captionbox.heard || '-'}</ValueRow>
        <ValueRow label={tr('Answer')}>{`${captionbox.body} pt`}</ValueRow>
        <ValueRow label={tr('More')}>{captionbox.more ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Hides in')}>{`${captionbox.hidesIn} ms`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Waiting answers')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(questionqueue.tone)}>{questionqueue.headline}</Text>
        <ValueRow label={tr('Waiting')}>{`${questionqueue.count} / ${questionqueue.max}`}</ValueRow>
        <ValueRow label={tr('Question')}>{questionqueue.head || '-'}</ValueRow>
        <ValueRow label={tr('On')}>{questionqueue.pill || '-'}</ValueRow>
        <ValueRow label={tr('Timeout')}>{`${questionqueue.timeout} ms`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Permissions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvalqueue.tone)}>{approvalqueue.headline}</Text>
        <ValueRow label={tr('Waiting')}>{`${approvalqueue.count} / ${approvalqueue.max}`}</ValueRow>
        <ValueRow label={tr('Request')}>{approvalqueue.head || '-'}</ValueRow>
        <ValueRow label={tr('On')}>{approvalqueue.pill || '-'}</ValueRow>
        <ValueRow label={tr('Mixed')}>{approvalqueue.mixed ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Shortcut keys')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(shortcutspecs.tone)}>{shortcutspecs.headline}</Text>
        <ValueRow label={tr('Open chat')}>{shortcutspecs.display || '-'}</ValueRow>
        <ValueRow label={tr('Island')}>{shortcutspecs.island || '-'}</ValueRow>
        <ValueRow label={tr('Enabled')}>{`${shortcutspecs.enabled} / ${shortcutspecs.actionCount}`}</ValueRow>
        <ValueRow label={tr('Clashes')}>{String(shortcutspecs.clashes.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Work stretch')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(workstreak.tone)}>{workstreak.headline}</Text>
        <ValueRow label={tr('Mood')}>{workstreak.mood}</ValueRow>
        <ValueRow label={tr('Worked')}>{workstreak.worked === null ? '-' : `${Math.round(workstreak.worked / 60000)} min`}</ValueRow>
        <ValueRow label={tr('Break after')}>{`${Math.round(workstreak.breakGap / 60000)} min`}</ValueRow>
        <ValueRow label={tr('Review')}>{`${workstreak.moments} / ${workstreak.needed}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Session host')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(claudehost.tone)}>{claudehost.headline}</Text>
        <ValueRow label={tr('App')}>{claudehost.name}</ValueRow>
        <ValueRow label={tr('Pill')}>{claudehost.pill}</ValueRow>
        <ValueRow label={tr('Hooks')}>{claudehost.hookLine}</ValueRow>
        <ValueRow label={tr('Terminals')}>{String(claudehost.terminalNames)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Session launch')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(launchscript.tone)}>{launchscript.headline}</Text>
        <ValueRow label={tr('Terminal')}>{launchscript.terminal}</ValueRow>
        <ValueRow label={tr('Way')}>{launchscript.way}</ValueRow>
        <ValueRow label={tr('Prompt')}>{launchscript.hasPrompt ? launchscript.prompt : '-'}</ValueRow>
        <ValueRow label={tr('Dropped')}>{String(launchscript.dropped)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Settings file')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(settingsfile.tone)}>{settingsfile.headline}</Text>
        <ValueRow label={tr('File')}>{settingsfile.file}</ValueRow>
        <ValueRow label={tr('Hooks')}>{String(settingsfile.hooks)}</ValueRow>
        <ValueRow label={tr('Backup')}>{settingsfile.backup}</ValueRow>
        <ValueRow label={tr('Safe')}>{settingsfile.safe ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Contributions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(contributions.tone)}>{contributions.headline}</Text>
        <ValueRow label={tr('Active days')}>{`${contributions.active} / ${contributions.days}`}</ValueRow>
        <ValueRow label={tr('Longest run')}>{`${contributions.longestRun} d`}</ValueRow>
        <ValueRow label={tr('Busiest')}>{contributions.busiest ? `${contributions.busiest.date} (${contributions.busiest.count})` : '-'}</ValueRow>
        <ValueRow label={tr('Weeks')}>{String(contributions.weeks)}</ValueRow>
      </CardSection>

      <CardSection title={tr('GitHub pulse')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pulseevents.tone)}>{pulseevents.headline}</Text>
        <ValueRow label={tr('My PRs')}>{String(pulseevents.mine)}</ValueRow>
        <ValueRow label={tr('To review')}>{String(pulseevents.review)}</ValueRow>
        <ValueRow label={tr('Events')}>{String(pulseevents.events.length)}</ValueRow>
        <ValueRow label={tr('Running')}>{pulseevents.pending ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone instructions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(phoneinstructions.tone)}>{phoneinstructions.headline}</Text>
        <ValueRow label={tr('Claude')}>{phoneinstructions.executable || tr('not found')}</ValueRow>
        <ValueRow label={tr('Poll')}>{`${Math.round(phoneinstructions.poll / 1000)} s`}</ValueRow>
        <ValueRow label={tr('Expires')}>{`${phoneinstructions.maxAge} min`}</ValueRow>
        <ValueRow label={tr('Ready')}>{phoneinstructions.canRun ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Call notes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(notebuilder.tone)}>{notebuilder.headline}</Text>
        <ValueRow label={tr('Lines')}>{String(notebuilder.lines)}</ValueRow>
        <ValueRow label={tr('Mine')}>{String(notebuilder.mine)}</ValueRow>
        <ValueRow label={tr('Others')}>{String(notebuilder.others)}</ValueRow>
        <ValueRow label={tr('Pause')}>{`${notebuilder.pauseSeconds} s`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Payments')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(stripebalance.tone)}>{stripebalance.headline}</Text>
        <ValueRow label={tr('Balance')}>{stripebalance.primary || '-'}</ValueRow>
        <ValueRow label={tr('Currencies')}>{String(stripebalance.currencies)}</ValueRow>
        <ValueRow label={tr('Charges')}>{String(stripebalance.charges)}</ValueRow>
        <ValueRow label={tr('Key')}>{stripebalance.secretKey}</ValueRow>
      </CardSection>

      <CardSection title={tr('Now playing bar')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(nowplayingbar.tone)}>{nowplayingbar.headline}</Text>
        <ValueRow label={tr('Elapsed')}>{nowplayingbar.elapsed}</ValueRow>
        <ValueRow label={tr('Left')}>{nowplayingbar.left || '-'}</ValueRow>
        <ValueRow label={tr('Volume')}>{`${nowplayingbar.volume}%`}</ValueRow>
        <ValueRow label={tr('Seek')}>{nowplayingbar.canSeek ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('File drop')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(clipboardpaste.tone)}>{clipboardpaste.headline}</Text>
        <ValueRow label={tr('Session')}>{clipboardpaste.target || '-'}</ValueRow>
        <ValueRow label={tr('Outcome')}>{clipboardpaste.outcome}</ValueRow>
        <ValueRow label={tr('Files')}>{String(clipboardpaste.files)}</ValueRow>
        <ValueRow label={tr('Restores')}>{clipboardpaste.restores ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Inbox')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(inboxsweep.tone)}>{inboxsweep.headline}</Text>
        <ValueRow label={tr('Entries')}>{String(inboxsweep.entries)}</ValueRow>
        <ValueRow label={tr('Removing')}>{String(inboxsweep.removing)}</ValueRow>
        <ValueRow label={tr('Kept')}>{String(inboxsweep.kept)}</ValueRow>
        <ValueRow label={tr('Keeps')}>{`${inboxsweep.keepDays} days`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Crypto')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cryptoquotes.tone)}>{cryptoquotes.headline}</Text>
        {cryptoquotes.rows.slice(0, 3).map((row) => (
          <ValueRow key={row.symbol} label={row.symbol}>{`${row.price} · ${row.change}`}</ValueRow>
        ))}
        <ValueRow label={tr('Up')}>{`${cryptoquotes.up} / ${cryptoquotes.coins}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Portfolio')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(portfolio.tone)}>{portfolio.headline}</Text>
        <ValueRow label={tr('Total')}>{portfolio.total}</ValueRow>
        <ValueRow label={tr('Holdings')}>{String(portfolio.holdings)}</ValueRow>
        <ValueRow label={tr('Accounts')}>{String(portfolio.exchanges)}</ValueRow>
        <ValueRow label={tr('Largest')}>{portfolio.largest ? `${portfolio.largest.symbol} ${Math.round(portfolio.largest.share * 100)}%` : '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spotlight')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(spotlightindex.tone)}>{spotlightindex.headline}</Text>
        <ValueRow label={tr('Records')}>{String(spotlightindex.records)}</ValueRow>
        <ValueRow label={tr('Expired')}>{String(spotlightindex.expired)}</ValueRow>
        <ValueRow label={tr('Keeps')}>{`${spotlightindex.expiryDays} days`}</ValueRow>
        <ValueRow label={tr('On')}>{spotlightindex.enabled ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Turn archive')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(turnarchive.tone)}>{turnarchive.headline}</Text>
        <ValueRow label={tr('Today')}>{String(turnarchive.turns)}</ValueRow>
        <ValueRow label={tr('Files')}>{String(turnarchive.files)}</ValueRow>
        <ValueRow label={tr('Lines')}>{turnarchive.lines}</ValueRow>
        <ValueRow label={tr('Per session')}>{String(turnarchive.kept)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Glow')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentbackdrop.tone)}>{agentbackdrop.headline}</Text>
        <ValueRow label={tr('Glow')}>{agentbackdrop.glow}</ValueRow>
        <ValueRow label={tr('Dull')}>{agentbackdrop.dull ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Points')}>{String(agentbackdrop.points.length)}</ValueRow>
        <ValueRow label={tr('Frames')}>{`${agentbackdrop.frameMs} ms`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Service detail')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(servicedetail.tone)}>{servicedetail.headline}</Text>
        <ValueRow label={tr('Tone')}>{`${servicedetail.toneName} · ${servicedetail.label}`}</ValueRow>
        <ValueRow label={tr('Sections')}>{String(servicedetail.sections)}</ValueRow>
        <ValueRow label={tr('Ask first')}>{String(servicedetail.confirmFirst)}</ValueRow>
        <ValueRow label={tr('Result')}>{servicedetail.result === null ? '-' : servicedetail.resultLine}</ValueRow>
      </CardSection>

      <CardSection title={tr('Services')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(servicesnapshot.tone)}>{servicesnapshot.headline}</Text>
        {servicesnapshot.rows.slice(0, 3).map((row) => (
          <ValueRow key={row.pill} label={row.pill.replace('integration_', '')}>{row.line}</ValueRow>
        ))}
        <ValueRow label={tr('Warnings')}>{String(servicesnapshot.warnings)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone alerts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(phonenotify.tone)}>{phonenotify.headline}</Text>
        <ValueRow label={tr('Quiet')}>{phonenotify.quiet ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Announced')}>{String(phonenotify.announced)}</ValueRow>
        <ValueRow label={tr('Silent')}>{String(phonenotify.silenced)}</ValueRow>
        <ValueRow label={tr('Fresh for')}>{`${phonenotify.fresh} min`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live activity')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveactivity.tone)}>{liveactivity.headline}</Text>
        <ValueRow label={tr('Shows')}>{liveactivity.compact}</ValueRow>
        <ValueRow label={tr('Steps')}>{`${liveactivity.bar.filter(Boolean).length} / ${liveactivity.bar.length}`}</ValueRow>
        <ValueRow label={tr('Tone')}>{liveactivity.toneName}</ValueRow>
        <ValueRow label={tr('Others')}>{String(liveactivity.others)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Call summary')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(notesummary.tone)}>{notesummary.headline}</Text>
        <ValueRow label={tr('Engine')}>{notesummary.label}</ValueRow>
        <ValueRow label={tr('Words')}>{String(notesummary.words)}</ValueRow>
        <ValueRow label={tr('Parts')}>{String(notesummary.parts)}</ValueRow>
        <ValueRow label={tr('Writes')}>{notesummary.writes ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Transcript fix')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(notecorrect.tone)}>{notecorrect.headline}</Text>
        <ValueRow label={tr('Fixed')}>{`${notecorrect.fixed} / ${notecorrect.lines}`}</ValueRow>
        <ValueRow label={tr('Batches')}>{String(notecorrect.batches)}</ValueRow>
        <ValueRow label={tr('Names')}>{String(notecorrect.names)}</ValueRow>
        <ValueRow label={tr('Plausible')}>{notecorrect.plausible ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation history')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(flowhistory.tone)}>{flowhistory.headline}</Text>
        <ValueRow label={tr('Today')}>{`${flowhistory.today} · ${flowhistory.todayTitle}`}</ValueRow>
        <ValueRow label={tr('Days')}>{String(flowhistory.days)}</ValueRow>
        <ValueRow label={tr('Words')}>{String(flowhistory.words)}</ValueRow>
        <ValueRow label={tr('Yesterday')}>{flowhistory.yesterdayTitle}</ValueRow>
      </CardSection>

      <CardSection title={tr('Clean-up check')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cleanup.tone)}>{cleanup.headline}</Text>
        <ValueRow label={tr('Believed')}>{cleanup.believed ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Growth')}>{`${cleanup.growth.toFixed(2)}×`}</ValueRow>
        <ValueRow label={tr('Model')}>{cleanup.model}</ValueRow>
        <ValueRow label={tr('Timeout')}>{`${cleanup.timeout}s`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Daily chart')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(insightbars.tone)}>{insightbars.headline}</Text>
        <ValueRow label={tr('Days')}>{String(insightbars.days)}</ValueRow>
        <ValueRow label={tr('Labels every')}>{String(insightbars.labelEvery)}</ValueRow>
        <ValueRow label={tr('Quiet days')}>{String(insightbars.quiet)}</ValueRow>
        <ValueRow label={tr('Apps')}>{insightbars.appsLine}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictation settings')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(flowsettings.tone)}>{flowsettings.headline}</Text>
        <ValueRow label={tr('Engine')}>{flowsettings.engine}</ValueRow>
        <ValueRow label={tr('Style')}>{flowsettings.style}</ValueRow>
        <ValueRow label={tr('History')}>{flowsettings.history}</ValueRow>
        <ValueRow label={tr('Apps')}>{flowsettings.styles}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dictionary')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictionary.tone)}>{dictionary.headline}</Text>
        <ValueRow label={tr('Words')}>{String(dictionary.words)}</ValueRow>
        <ValueRow label={tr('Replacements')}>{String(dictionary.replacements)}</ValueRow>
        <ValueRow label={tr('Snippets')}>{String(dictionary.snippets)}</ValueRow>
        <ValueRow label={tr('Latest')}>{dictionary.lastSnippet ?? dictionary.lastReplacement ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mochi troupe')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mochitroupe.tone)}>{mochitroupe.headline}</Text>
        <ValueRow label={tr('Walking')}>{String(mochitroupe.roaming)}</ValueRow>
        <ValueRow label={tr('Walkers')}>{String(mochitroupe.walkers)}</ValueRow>
        <ValueRow label={tr('Meeting')}>{mochitroupe.line}</ValueRow>
        <ValueRow label={tr('Speed')}>{`${mochitroupe.speed[0]}–${mochitroupe.speed[1]}/s`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pill frame')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pillframe.tone)}>{pillframe.headline}</Text>
        <ValueRow label={tr('Phase')}>{pillframe.phase}</ValueRow>
        <ValueRow label={tr('Size')}>{`${pillframe.width} × ${pillframe.height}`}</ValueRow>
        <ValueRow label={tr('Bars')}>{String(pillframe.bars)}</ValueRow>
        <ValueRow label={tr('Announcement')}>{pillframe.announcement ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Speech model')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(modeldownload.tone)}>{modeldownload.headline}</Text>
        <ValueRow label={tr('State')}>{modeldownload.state}</ValueRow>
        <ValueRow label={tr('Action')}>{modeldownload.action}</ValueRow>
        <ValueRow label={tr('Languages')}>{String(modeldownload.languages)}</ValueRow>
        <ValueRow label={tr('Model')}>{modeldownload.model}</ValueRow>
      </CardSection>

      <CardSection title={tr('Translate to')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(flowlanguages.tone)}>{flowlanguages.headline}</Text>
        <ValueRow label={tr('Language')}>{flowlanguages.chosen}</ValueRow>
        <ValueRow label={tr('Languages')}>{String(flowlanguages.languages)}</ValueRow>
        <ValueRow label={tr('Variants')}>{String(flowlanguages.variants)}</ValueRow>
        <ValueRow label={tr('Family')}>{flowlanguages.family ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spoken mail')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicemail.tone)}>{voicemail.headline}</Text>
        <ValueRow label={tr('To')}>{voicemail.recipient || '—'}</ValueRow>
        <ValueRow label={tr('Subject')}>{voicemail.subject ?? '—'}</ValueRow>
        <ValueRow label={tr('File')}>{voicemail.file ?? '—'}</ValueRow>
        <ValueRow label={tr('Folder')}>{voicemail.folder ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spoken question')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicetopics.tone)}>{voicetopics.headline}</Text>
        <ValueRow label={tr('Topic')}>{voicetopics.label}</ValueRow>
        <ValueRow label={tr('Question')}>{voicetopics.question ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Action')}>{voicetopics.action ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Service')}>{voicetopics.service ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spoken answer')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voiceanswer.tone)}>{voiceanswer.headline}</Text>
        <Text size="footnote">{voiceanswer.line}</Text>
        <ValueRow label={tr('Service')}>{voiceanswer.service}</ValueRow>
        <ValueRow label={tr('Language')}>{voiceanswer.french ? 'fr' : 'en'}</ValueRow>
        <ValueRow label={tr('Sessions')}>{String(voiceanswer.sessions)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice settings')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicesettings.tone)}>{voicesettings.headline}</Text>
        <ValueRow label={tr('Language')}>{voicesettings.language}</ValueRow>
        <ValueRow label={tr('Listens')}>{voicesettings.listen}</ValueRow>
        <ValueRow label={tr('Engine')}>{voicesettings.engine}</ValueRow>
        <ValueRow label={tr('Microphone')}>{voicesettings.mic}</ValueRow>
      </CardSection>

      <CardSection title={tr('Turn snapshot')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(turnsnapshot.tone)}>{turnsnapshot.headline}</Text>
        <ValueRow label={tr('Prompt')}>{turnsnapshot.prompt || '—'}</ValueRow>
        <ValueRow label={tr('Files')}>{`${turnsnapshot.files} (${turnsnapshot.new} ${tr('new')})`}</ValueRow>
        <ValueRow label={tr('Lines')}>{`+${turnsnapshot.added} −${turnsnapshot.removed}`}</ValueRow>
        <ValueRow label={tr('Failed')}>{String(turnsnapshot.failed)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spoken parse')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voiceparse.tone)}>{voiceparse.headline}</Text>
        <ValueRow label={tr('Cleaned')}>{voiceparse.line || '—'}</ValueRow>
        <ValueRow label={tr('Words')}>{String(voiceparse.words)}</ValueRow>
        <ValueRow label={tr('Parts')}>{String(voiceparse.parts.length)}</ValueRow>
        <ValueRow label={tr('Volume')}>{voiceparse.volume === null ? '—' : String(voiceparse.volume)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Web search')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voiceweb.tone)}>{voiceweb.headline}</Text>
        <ValueRow label={tr('Query')}>{voiceweb.query ?? '—'}</ValueRow>
        <ValueRow label={tr('Question')}>{voiceweb.question ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Request')}>{voiceweb.request ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('App')}>{voiceweb.app ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('WhatsApp gateway')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(whatsappgateway.tone)}>{whatsappgateway.headline}</Text>
        <ValueRow label={tr('Gateway')}>{whatsappgateway.name}</ValueRow>
        <ValueRow label={tr('Verified')}>{whatsappgateway.verified ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Media')}>{whatsappgateway.media ?? '—'}</ValueRow>
        <ValueRow label={tr('Chat')}>{whatsappgateway.chat ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('WhatsApp link')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(whatsapprest.tone)}>{whatsapprest.headline}</Text>
        <ValueRow label={tr('Device')}>{whatsapprest.device ?? '—'}</ValueRow>
        <ValueRow label={tr('Link')}>{whatsapprest.link ?? '—'}</ValueRow>
        <ValueRow label={tr('Version')}>{whatsapprest.version ?? '—'}</ValueRow>
        <ValueRow label={tr('Zip')}>{whatsapprest.zip ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Hub pages')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(hubpages.tone)}>{hubpages.headline}</Text>
        <ValueRow label={tr('Page')}>{hubpages.title || '—'}</ValueRow>
        <ValueRow label={tr('Group')}>{hubpages.group || '—'}</ValueRow>
        <ValueRow label={tr('Pages')}>{String(hubpages.pages.length)}</ValueRow>
        <ValueRow label={tr('Next')}>{hubpages.next || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone tap')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(phoneactions.tone)}>{phoneactions.headline}</Text>
        <ValueRow label={tr('Decision')}>{phoneactions.decision}</ValueRow>
        <ValueRow label={tr('Unlock')}>{phoneactions.unlock ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Pill')}>{phoneactions.pill || '—'}</ValueRow>
        <ValueRow label={tr('Reply')}>{phoneactions.reply ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Time pull')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatpull.tone)}>{chatpull.headline}</Text>
        <ValueRow label={tr('Reveal')}>{`${Math.round(chatpull.reveal * 100)}%`}</ValueRow>
        <ValueRow label={tr('Pull')}>{`${Math.round(chatpull.pull)} px`}</ValueRow>
        <ValueRow label={tr('Settle')}>{`${chatpull.settle} · ${Math.round(chatpull.ms)} ms`}</ValueRow>
        <ValueRow label={tr('Pan')}>{chatpull.pan ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('App links')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(applinks.tone)}>{applinks.headline}</Text>
        <ValueRow label={tr('Opens')}>{applinks.href ?? applinks.web ?? '—'}</ValueRow>
        <ValueRow label={tr('App')}>{applinks.app ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Sections')}>{String(applinks.sections)}</ValueRow>
        <ValueRow label={tr('Chat')}>{applinks.chat}</ValueRow>
      </CardSection>

      <CardSection title={tr('Type scale')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(typescale.tone)}>{typescale.headline}</Text>
        <ValueRow label={tr('Style')}>{`${typescale.os} · ${typescale.style}`}</ValueRow>
        <ValueRow label={tr('Weight')}>{typescale.weight ?? '—'}</ValueRow>
        <ValueRow label={tr('Variant')}>{`${typescale.variant} · ${typescale.variantSize ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Chrome max')}>{`${typescale.chromeMax}×`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Picture zoom')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(picturezoom.tone)}>{picturezoom.headline}</Text>
        <ValueRow label={tr('Double tap')}>{`${picturezoom.doubleTap.toFixed(2)}×`}</ValueRow>
        <ValueRow label={tr('Most')}>{`${picturezoom.max.toFixed(1)}×`}</ValueRow>
        <ValueRow label={tr('Pan room')}>{`${Math.round(picturezoom.roomX)} × ${Math.round(picturezoom.roomY)}`}</ValueRow>
        <ValueRow label={tr('Closes')}>{picturezoom.closes ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Bot check')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(humancheck.tone)}>{humancheck.headline}</Text>
        <ValueRow label={tr('Event')}>{humancheck.event ?? '—'}</ValueRow>
        <ValueRow label={tr('Stays')}>{humancheck.stays ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Broken')}>{humancheck.broken ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Actions')}>{String(humancheck.actions.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Message receipts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(messagereceipts.tone)}>{messagereceipts.headline}</Text>
        <ValueRow label={tr('Status')}>{messagereceipts.status ?? '—'}</ValueRow>
        <ValueRow label={tr('Ticks')}>{messagereceipts.ticks}</ValueRow>
        <ValueRow label={tr('Seen')}>{String(messagereceipts.seen.length)}</ValueRow>
        <ValueRow label={tr('Done')}>{messagereceipts.done ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat look')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatlook.tone)}>{chatlook.headline}</Text>
        <ValueRow label={tr('Style')}>{chatlook.style}</ValueRow>
        <ValueRow label={tr('Tone')}>{chatlook.chatTone}</ValueRow>
        <ValueRow label={tr('Words')}>{`${chatlook.words} / ${chatlook.lineHeight}`}</ValueRow>
        <ValueRow label={tr('Faces')}>{chatlook.faces ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Wallpaper')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(wallpaper.tone)}>{wallpaper.headline}</Text>
        <ValueRow label={tr('Kind')}>{wallpaper.label}</ValueRow>
        <ValueRow label={tr('Color')}>{wallpaper.color ?? '—'}</ValueRow>
        <ValueRow label={tr('Own')}>{wallpaper.own ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Hues')}>{String(wallpaper.hues.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Canvas camera')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(canvascamera.tone)}>{canvascamera.headline}</Text>
        <ValueRow label={tr('Zoom')}>{`${canvascamera.zoom.toFixed(2)}×`}</ValueRow>
        <ValueRow label={tr('View')}>{`${Math.round(canvascamera.view.w)} × ${Math.round(canvascamera.view.h)}`}</ValueRow>
        <ValueRow label={tr('Dots')}>{`${Math.round(canvascamera.dots)} px`}</ValueRow>
        <ValueRow label={tr('Max')}>{`${canvascamera.maxZoom}×`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Sheet camera')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sheetcamera.tone)}>{sheetcamera.headline}</Text>
        <ValueRow label={tr('Rows')}>{String(sheetcamera.rows)}</ValueRow>
        <ValueRow label={tr('Cols')}>{String(sheetcamera.cols)}</ValueRow>
        <ValueRow label={tr('Frozen')}>{`${sheetcamera.frozen.x} × ${sheetcamera.frozen.y}`}</ValueRow>
        <ValueRow label={tr('Visible')}>{`${sheetcamera.visible.r1}–${sheetcamera.visible.r2}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Servers')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(serverplaces.tone)}>{serverplaces.headline}</Text>
        <ValueRow label={tr('Places')}>{String(serverplaces.signedIn.length)}</ValueRow>
        <ValueRow label={tr('Host')}>{serverplaces.host}</ValueRow>
        <ValueRow label={tr('Prefix')}>{serverplaces.prefix || '—'}</ValueRow>
        <ValueRow label={tr('Slug')}>{serverplaces.slug}</ValueRow>
      </CardSection>

      <CardSection title={tr('Conversations')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(conversations.tone)}>{conversations.headline}</Text>
        <ValueRow label={tr('Unread')}>{String(conversations.unread)}</ValueRow>
        <ValueRow label={tr('Threads')}>{String(conversations.threads)}</ValueRow>
        <ValueRow label={tr('Waiting')}>{String(conversations.waiting)}</ValueRow>
        <ValueRow label={tr('On top')}>{conversations.favoritesFirst ?? '—'}</ValueRow>
        <ValueRow label={tr('Mission')}>{conversations.mission ? conversations.mission : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Sky field')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(skyfield.tone)}>{skyfield.headline}</Text>
        <ValueRow label={tr('Tone')}>{String(skyfield.webTone)}</ValueRow>
        <ValueRow label={tr('Sky')}>{skyfield.sky.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Sprites')}>{String(skyfield.sprites)}</ValueRow>
        <ValueRow label={tr('Grid')}>{`${skyfield.grid.w} × ${skyfield.grid.h}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Canvas board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(canvasboard.tone)}>{canvasboard.headline}</Text>
        <ValueRow label={tr('Points')}>{String(canvasboard.stroke.points.length / 2)}</ValueRow>
        <ValueRow label={tr('Pen')}>{`${canvasboard.pen.color} · ${canvasboard.pen.width}`}</ValueRow>
        <ValueRow label={tr('Pending')}>{canvasboard.pending}</ValueRow>
        <ValueRow label={tr('Crop')}>{`${Math.round(canvasboard.cropped.w)} × ${Math.round(canvasboard.cropped.h)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live talk')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(livetalk.tone)}>{livetalk.headline}</Text>
        <ValueRow label={tr('Pins')}>{`${livetalk.pins} · ${livetalk.open} ${tr('open')}`}</ValueRow>
        <ValueRow label={tr('Agent')}>{livetalk.agent ?? '—'}</ValueRow>
        <ValueRow label={tr('Draft')}>{livetalk.draft ? `#${livetalk.draft.n}` : '—'}</ValueRow>
        <ValueRow label={tr('Quote')}>{livetalk.quote.time != null ? `${livetalk.quote.time}s` : livetalk.quote.label}</ValueRow>
      </CardSection>

      <CardSection title={tr('File cards')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(fileview.tone)}>{fileview.headline}</Text>
        <ValueRow label={tr('Type')}>{`${fileview.picture.type} · ${fileview.picture.ext}`}</ValueRow>
        <ValueRow label={tr('Video')}>{fileview.clock}</ValueRow>
        <ValueRow label={tr('Tile')}>{`${fileview.tile.width} px`}</ValueRow>
        <ValueRow label={tr('PDF')}>{fileview.pdf.previewable ? tr('Preview') : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Slide deck')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(slidedeck.tone)}>{slidedeck.headline}</Text>
        <ValueRow label={tr('Scale')}>{slidedeck.scale.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Slide')}>{`${Math.round(slidedeck.height)} pt`}</ValueRow>
        <ValueRow label={tr('Paragraphs')}>{String(slidedeck.paragraphs.length)}</ValueRow>
        <ValueRow label={tr('Starts')}>{`#${slidedeck.start + 1}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Calendar pager')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(calendarpager.tone)}>{calendarpager.headline}</Text>
        <ValueRow label={tr('Today')}>{calendarpager.today}</ValueRow>
        <ValueRow label={tr('Week')}>{calendarpager.weekStart}</ValueRow>
        <ValueRow label={tr('Month')}>{calendarpager.monthStart}</ValueRow>
        <ValueRow label={tr('Grid')}>{`${calendarpager.weeks.length} ${tr('weeks')}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Connector gallery')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(connectorgallery.tone)}>{connectorgallery.headline}</Text>
        <ValueRow label={tr('Suggested')}>{connectorgallery.suggestions.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Tiles')}>{String(connectorgallery.tiles.length)}</ValueRow>
        <ValueRow label={tr('Sign in')}>{connectorgallery.how.slack}</ValueRow>
        <ValueRow label={tr('Monogram')}>{connectorgallery.monogram}</ValueRow>
      </CardSection>

      <CardSection title={tr('Vault shelf')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(vaultshelf.tone)}>{vaultshelf.headline}</Text>
        <ValueRow label={tr('Tab')}>{vaultshelf.tab}</ValueRow>
        <ValueRow label={tr('Line')}>{vaultshelf.line || '—'}</ValueRow>
        <ValueRow label={tr('Key name')}>{vaultshelf.keyName || '—'}</ValueRow>
        <ValueRow label={tr('Website')}>{vaultshelf.website ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Routine board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(routineboard.tone)}>{routineboard.headline}</Text>
        <ValueRow label={tr('Live')}>{String(routineboard.counts.active)}</ValueRow>
        <ValueRow label={tr('Paused')}>{String(routineboard.counts.paused)}</ValueRow>
        <ValueRow label={tr('Next')}>{routineboard.next.kind}</ValueRow>
        <ValueRow label={tr('Runs')}>{routineboard.caption.kind}</ValueRow>
      </CardSection>

      <CardSection title={tr('Settings board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(settingsboard.tone)}>{settingsboard.headline}</Text>
        <ValueRow label={tr('Sections')}>{String(settingsboard.count)}</ValueRow>
        <ValueRow label={tr('Groups')}>{String(settingsboard.groupsCount)}</ValueRow>
        <ValueRow label={tr('Personal')}>{settingsboard.personal.main.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Advanced')}>{settingsboard.personal.advanced.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat rows')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatrows.tone)}>{chatrows.headline}</Text>
        <ValueRow label={tr('Words')}>{`${chatrows.text.name[0]} / ${chatrows.text.name[1]}`}</ValueRow>
        <ValueRow label={tr('Grouped')}>{chatrows.grouped ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Reactions')}>{String(chatrows.pills.length)}</ValueRow>
        <ValueRow label={tr('Pins')}>{String(chatrows.pins.length)}</ValueRow>
        <ValueRow label={tr('Title')}>{chatrows.title || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('You sky')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(yousky.tone)}>{yousky.headline}</Text>
        <ValueRow label={tr('Reach')}>{yousky.reach.toFixed(0)}</ValueRow>
        <ValueRow label={tr('Density')}>{yousky.pulling.dens.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Armed')}>{yousky.armed.at ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Mark')}>{`${Math.round(yousky.geometry.cells)} cells`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dashboard board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dashboardboard.tone)}>{dashboardboard.headline}</Text>
        <ValueRow label={tr('Rows')}>{dashboardboard.rowSizes.join(' · ')}</ValueRow>
        <ValueRow label={tr('Numbers')}>{dashboardboard.numbers.join(', ')}</ValueRow>
        <ValueRow label={tr('Phase')}>{dashboardboard.phase}</ValueRow>
        <ValueRow label={tr('Action')}>{dashboardboard.action}</ValueRow>
      </CardSection>

      <CardSection title={tr('Video controls')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(videocontrols.tone)}>{videocontrols.headline}</Text>
        <ValueRow label={tr('Clock')}>{videocontrols.time}</ValueRow>
        <ValueRow label={tr('Track')}>{videocontrols.track.half.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Rest')}>{videocontrols.rest ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Step')}>{`${videocontrols.stepSize}s`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Issue board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(issueboard.tone)}>{issueboard.headline}</Text>
        <ValueRow label={tr('Sections')}>{String(issueboard.sections.length)}</ValueRow>
        <ValueRow label={tr('Tasks')}>{issueboard.tasks.map(task => task.items).reduce((a, b) => a + b, 0).toString()}</ValueRow>
        <ValueRow label={tr('Title')}>{issueboard.title}</ValueRow>
        <ValueRow label={tr('Late')}>{issueboard.late ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice gesture')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicegesture.tone)}>{voicegesture.headline}</Text>
        <ValueRow label={tr('Columns')}>{String(voicegesture.played.count)}</ValueRow>
        <ValueRow label={tr('Level')}>{voicegesture.levels.loud.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Retry')}>{`${voicegesture.retry[0] / 1000}s`}</ValueRow>
        <ValueRow label={tr('Verdict')}>{voicegesture.verdict.ok}</ValueRow>
      </CardSection>

      <CardSection title={tr('Code sessions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(codesessions.tone)}>{codesessions.headline}</Text>
        <ValueRow label={tr('Repos')}>{codesessions.groups.map(group => group.repo).join(', ')}</ValueRow>
        <ValueRow label={tr('Branch')}>{codesessions.branch}</ValueRow>
        <ValueRow label={tr('Stats')}>{codesessions.stats.words ?? '—'}</ValueRow>
        <ValueRow label={tr('Files')}>{String(codesessions.folders.top.files.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Screen viewport')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(screenviewport.tone)}>{screenviewport.headline}</Text>
        <ValueRow label={tr('Fit')}>{screenviewport.fit.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Control')}>{screenviewport.control.toFixed(2)}</ValueRow>
        <ValueRow label={tr('Desktop')}>{`${screenviewport.desk.w} × ${screenviewport.desk.h}`}</ValueRow>
        <ValueRow label={tr('Tap')}>{screenviewport.press.act ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Member invites')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(memberinvites.tone)}>{memberinvites.headline}</Text>
        <ValueRow label={tr('Pending')}>{String(memberinvites.pending)}</ValueRow>
        <ValueRow label={tr('Inviters')}>{memberinvites.inviters.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Addresses')}>{String(memberinvites.addresses.length)}</ValueRow>
        <ValueRow label={tr('Link')}>{memberinvites.link ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dock places')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dockplaces.tone)}>{dockplaces.headline}</Text>
        <ValueRow label={tr('Tabs')}>{dockplaces.dock.join(', ')}</ValueRow>
        <ValueRow label={tr('Menu')}>{dockplaces.menu.join(', ')}</ValueRow>
        <ValueRow label={tr('Sheets')}>{String(dockplaces.sheets.length)}</ValueRow>
        <ValueRow label={tr('Place')}>{dockplaces.places.here.kind}</ValueRow>
      </CardSection>

      <CardSection title={tr('Reminders')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(reminders.tone)}>{reminders.headline}</Text>
        <ValueRow label={tr('Quick times')}>{reminders.presets.map((p) => p.preset).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Clock')}>{reminders.clock}</ValueRow>
        <ValueRow label={tr('Stepper')}>{`${String(reminders.step.hour).padStart(2, '0')}:${String(reminders.step.minute).padStart(2, '0')}`}</ValueRow>
        <ValueRow label={tr('ISO')}>{reminders.iso}</ValueRow>
      </CardSection>

      <CardSection title={tr('Wiki')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(wiki.tone)}>{wiki.headline}</Text>
        <ValueRow label={tr('Pinned')}>{wiki.home.pinned.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Folders')}>{wiki.folders.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Pages')}>{String(wiki.count)}</ValueRow>
        <ValueRow label={tr('Continue')}>{wiki.continueWith.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Constellation')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(constellation.tone)}>{constellation.headline}</Text>
        <ValueRow label={tr('Most linked')}>{constellation.mostLinked ?? '—'}</ValueRow>
        <ValueRow label={tr('Memory stars')}>{String(constellation.memory.stars.length)}</ValueRow>
        <ValueRow label={tr('Wiki stars')}>{String(constellation.wiki.stars.length)}</ValueRow>
        <ValueRow label={tr('Strongest')}>{`${constellation.strongest.stars} ★ · ${constellation.strongest.links} links`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Your account')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(accountform.tone)}>{accountform.headline}</Text>
        <ValueRow label={tr('Handle')}>{`@${accountform.handles.normalized}`}</ValueRow>
        <ValueRow label={tr('Name')}>{accountform.changes.name ?? '—'}</ValueRow>
        <ValueRow label={tr('Timezone')}>{accountform.changes.timezone ?? '—'}</ValueRow>
        <ValueRow label={tr('Issues')}>{String(accountform.issues)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Color picker')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(colorpick.tone)}>{colorpick.headline}</Text>
        <ValueRow label={tr('Red')}>{`${colorpick.colors.red.hex} → ${colorpick.tiles.red.top}`}</ValueRow>
        <ValueRow label={tr('Blue')}>{`${colorpick.colors.blue.hex} → ${colorpick.tiles.blue.top}`}</ValueRow>
        <ValueRow label={tr('Half mix')}>{colorpick.mix.half}</ValueRow>
        <ValueRow label={tr('White luminance')}>{colorpick.luminance.white.toFixed(3)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent editor')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentedit.tone)}>{agentedit.headline}</Text>
        <ValueRow label={tr('Look')}>{`${agentedit.looks.preset.color} · ${agentedit.looks.preset.eyes} · ${agentedit.looks.preset.accessory}`}</ValueRow>
        <ValueRow label={tr('Shuffled')}>{`${agentedit.looks.shuffled.color} · ${agentedit.looks.shuffled.eyes}`}</ValueRow>
        <ValueRow label={tr('Fields')}>{agentedit.fields.admin.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('First step')}>{agentedit.steps.first ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Dashboard kinds')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dashboardkinds.tone)}>{dashboardkinds.headline}</Text>
        <ValueRow label={tr('Funnel')}>{`${String(dashboardkinds.funnel.length)} steps · ${String(dashboardkinds.funnel[0]?.value ?? 0)}`}</ValueRow>
        <ValueRow label={tr('Parts')}>{dashboardkinds.parts.map((p) => `${p.label} ${p.pct}%`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Calendar')}>{`${String(dashboardkinds.grid.weeks)} weeks · ${String(dashboardkinds.grid.cells.length)} cells`}</ValueRow>
        <ValueRow label={tr('Ticks')}>{`${dashboardkinds.ticks.ok} · ${dashboardkinds.ticks.slow} · ${dashboardkinds.ticks.down}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Team board')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(teamboard.tone)}>{teamboard.headline}</Text>
        <ValueRow label={tr('Sectors')}>{teamboard.sections.map((s) => s.title ?? s.key).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Chart')}>{teamboard.chart.map((c) => c.title ?? c.key).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Map')}>{teamboard.map.map((c) => c.title ?? c.key).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Rows')}>{String(teamboard.rows.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Sheet editor')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sheetedit.tone)}>{sheetedit.headline}</Text>
        <ValueRow label={tr('Formula')}>{sheetedit.insert.text}</ValueRow>
        <ValueRow label={tr('Swapped')}>{sheetedit.insert.swapped}</ValueRow>
        <ValueRow label={tr('Cell')}>{`${sheetedit.labels.cell} · ${sheetedit.labels.box}`}</ValueRow>
        <ValueRow label={tr('Lines')}>{String(sheetedit.segments.length / 4)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Device notices')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(devicenotices.tone)}>{devicenotices.headline}</Text>
        <ValueRow label={tr('Device')}>{devicenotices.notices.join?.device ?? '—'}</ValueRow>
        <ValueRow label={tr('Tool')}>{devicenotices.notices.tool?.tool ?? '—'}</ValueRow>
        <ValueRow label={tr('Waiting')}>{devicenotices.waits.waiting ? 'yes' : 'no'}</ValueRow>
        <ValueRow label={tr('Hosts')}>{devicenotices.devices.hosts.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Presence')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(presence.tone)}>{presence.headline}</Text>
        <ValueRow label={tr('Availability')}>{presence.availability.map((a) => `${a.choice} → ${a.presence}`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Draft')}>{`${presence.draft.availability} · ${presence.draft.emoji ?? ''} ${presence.draft.text}`}</ValueRow>
        <ValueRow label={tr('Faces')}>{`${presence.faces.working} · ${presence.faces.waiting} · ${presence.faces.held}`}</ValueRow>
        <ValueRow label={tr('Words')}>{`${presence.words.online} · ${presence.words.idle} · ${presence.words.waiting}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Document editor')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(docedit.tone)}>{docedit.headline}</Text>
        <ValueRow label={tr('Runs')}>{`${docedit.runs.text} → ${docedit.runs.slice}`}</ValueRow>
        <ValueRow label={tr('Diff')}>{docedit.diff.middle ? `at ${String(docedit.diff.middle.at)} + ${docedit.diff.middle.insert}` : '—'}</ValueRow>
        <ValueRow label={tr('Styles')}>{docedit.styles.join(', ')}</ValueRow>
        <ValueRow label={tr('Numbers')}>{docedit.blocks.numbers.map((n) => `${n.id}:${n.number}`).join(' · ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live room')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveroom.tone)}>{liveroom.headline}</Text>
        <ValueRow label={tr('Status')}>{`${liveroom.statuses.saved} · ${liveroom.statuses.saving} · ${liveroom.statuses.kept}`}</ValueRow>
        <ValueRow label={tr('Here')}>{liveroom.here.shown.map((p) => p.name).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Where')}>{liveroom.wheres.range.label ?? liveroom.wheres.range.kind}</ValueRow>
        <ValueRow label={tr('Office')}>{`${liveroom.office.sheets} · ${liveroom.office.deck} · ${liveroom.office.word}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live routes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveroutes.tone)}>{liveroutes.headline}</Text>
        <ValueRow label={tr('Screens')}>{liveroutes.screens.map((s) => `${s.kind} → ${s.screen}`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Slide')}>{liveroutes.routes.slide.pathname}</ValueRow>
        <ValueRow label={tr('Presenting')}>{`${liveroutes.routes.showAt.params.at ?? '—'} · ${liveroutes.routes.showFollow.params.follow ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Tools')}>{liveroutes.tools.map((t) => t.tool).join(', ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Tool review')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(toolreview.tone)}>{toolreview.headline}</Text>
        <ValueRow label={tr('Steps')}>{toolreview.steps.catalog.join(' → ')}</ValueRow>
        <ValueRow label={tr('Pending')}>{String(toolreview.pending)}</ValueRow>
        <ValueRow label={tr('Subjects')}>{toolreview.subjects.map((s) => s.label).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Chosen')}>{toolreview.state.chosen}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat peek')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatpeek.tone)}>{chatpeek.headline}</Text>
        <ValueRow label={tr('Pull')}>{`${String(chatpeek.pull.past)} · ${String(chatpeek.arms.at)}`}</ValueRow>
        <ValueRow label={tr('Who')}>{chatpeek.who.dm ?? chatpeek.who.last ?? '—'}</ValueRow>
        <ValueRow label={tr('Team')}>{chatpeek.team.peekers.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Faces')}>{String(chatpeek.team.wide.faces)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Waiting now')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(waitingnow.tone)}>{waitingnow.headline}</Text>
        <ValueRow label={tr('Waiting')}>{String(waitingnow.count)}</ValueRow>
        <ValueRow label={tr('First')}>{waitingnow.stack.first?.title ?? '—'}</ValueRow>
        <ValueRow label={tr('Finished')}>{waitingnow.finished.map((f) => f.what ?? f.kind).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Greeting')}>{waitingnow.greeting.kind}</ValueRow>
      </CardSection>

      <CardSection title={tr('Invite links')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(authinvites.tone)}>{authinvites.headline}</Text>
        <ValueRow label={tr('Token')}>{authinvites.tokens.good ? 'ok' : '—'}</ValueRow>
        <ValueRow label={tr('Email invite')}>{authinvites.invites.email?.kind ?? '—'}</ValueRow>
        <ValueRow label={tr('After sign-in')}>{authinvites.invites.afterLink?.kind ?? '—'}</ValueRow>
        <ValueRow label={tr('Steps')}>{authinvites.steps.join(' → ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chats layout')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatsarrange.tone)}>{chatsarrange.headline}</Text>
        <ValueRow label={tr('Order')}>{chatsarrange.parsed.layout.order.join(' → ')}</ValueRow>
        <ValueRow label={tr('Hidden')}>{chatsarrange.parsed.layout.hidden.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('First chat')}>{chatsarrange.chats.first?.channelId ?? '—'}</ValueRow>
        <ValueRow label={tr('Handoff')}>{chatsarrange.handoffs.toPush?.kind ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Team lines')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(teamlines.tone)}>{teamlines.headline}</Text>
        <ValueRow label={tr('Waiting')}>{teamlines.waiting.map((l) => l.agentName).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Working')}>{teamlines.working.map((l) => l.agentName).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Free')}>{teamlines.free.map((l) => l.agentName).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Spend')}>{`${teamlines.spend.money.kind} · ${teamlines.spend.money.fraction.toFixed(2)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Sign-in steps')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(signinsteps.tone)}>{signinsteps.headline}</Text>
        <ValueRow label={tr('Steps')}>{signinsteps.steps.join(' → ')}</ValueRow>
        <ValueRow label={tr('Path')}>{signinsteps.step.path}</ValueRow>
        <ValueRow label={tr('Depth')}>{String(signinsteps.depth.two)}</ValueRow>
        <ValueRow label={tr('Threads')}>{signinsteps.threads.working.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Picker lists')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pickersections.tone)}>{pickersections.headline}</Text>
        <ValueRow label={tr('Sections')}>{pickersections.sections.map((s) => s.title ?? s.key).join(', ')}</ValueRow>
        <ValueRow label={tr('Levels')}>{pickersections.levels.join(', ')}</ValueRow>
        <ValueRow label={tr('Connectors')}>{pickersections.hrefs.root}</ValueRow>
        <ValueRow label={tr('Search from')}>{String(pickersections.searchFrom)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mission track')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(missiontrack.tone)}>{missiontrack.headline}</Text>
        <ValueRow label={tr('Track')}>{missiontrack.track.items.join(' · ')}</ValueRow>
        <ValueRow label={tr('Progress')}>{`${String(missiontrack.progress.items[0])} / ${String(missiontrack.progress.items[1])}`}</ValueRow>
        <ValueRow label={tr('Waiting')}>{String(missiontrack.mission.waiting)}</ValueRow>
        <ValueRow label={tr('Sessions')}>{missiontrack.sessions.live.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pixel strips')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pixelstrips.tone)}>{pixelstrips.headline}</Text>
        <ValueRow label={tr('Strip')}>{`${String(pixelstrips.strip.width)} · ${String(pixelstrips.strip.cells)} cells`}</ValueRow>
        <ValueRow label={tr('Month')}>{`${pixelstrips.month.now.days} days · ${String(pixelstrips.month.cells)} cells`}</ValueRow>
        <ValueRow label={tr('Colors')}>{pixelstrips.strip.runs.map((r) => r.color).join(', ')}</ValueRow>
        <ValueRow label={tr('Sprite')}>{pixelstrips.tones.spriteSky}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent import')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(importphone.tone)}>{importphone.headline}</Text>
        <ValueRow label={tr('Agents')}>{importphone.agents.map((a) => a.name).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Coming')}>{importphone.groups.map((g) => `${g.kind} ${String(g.coming)}/${String(g.total)}`).join(' · ') || '—'}</ValueRow>
        <ValueRow label={tr('Arrived')}>{`${String(importphone.counts.done)} / ${String(importphone.counts.total)}`}</ValueRow>
        <ValueRow label={tr('Landing')}>{importphone.landing.single?.href ?? tr('Agents')}</ValueRow>
        <ValueRow label={tr('Paste')}>{importphone.paste.link ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Task manager')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(taskmanager.tone)}>{taskmanager.headline}</Text>
        <ValueRow label={tr('Working')}>{String(taskmanager.agent.working)}</ValueRow>
        <ValueRow label={tr('Waiting')}>{String(taskmanager.agent.waiting)}</ValueRow>
        <ValueRow label={tr('On you')}>{taskmanager.grouped.you.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Busy')}>{taskmanager.busy.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Badge')}>{`${taskmanager.badge.mark} · ${String(taskmanager.badge.count)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Approval card')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvalcard.tone)}>{approvalcard.headline}</Text>
        <ValueRow label={tr('Requests')}>{approvalcard.card.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Waiting')}>{`${String(approvalcard.scope.waiting)} · ${String(approvalcard.scope.ids.length)}`}</ValueRow>
        <ValueRow label={tr('Runs')}>{approvalcard.runs.map((r) => r.join('+')).join(' · ') || '—'}</ValueRow>
        <ValueRow label={tr('Phases')}>{`${approvalcard.phases.queued} · ${approvalcard.phases.running}`}</ValueRow>
        <ValueRow label={tr('Digest')}>{approvalcard.digest.rows.map((r) => `${r.title} ${String(r.count)}`).join(' · ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Artifact kinds')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(artifacts.tone)}>{artifacts.headline}</Text>
        <ValueRow label={tr('Kinds')}>{artifacts.kinds.join(', ')}</ValueRow>
        <ValueRow label={tr('Files')}>{artifacts.refs.map((r) => r.kind).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Patch')}>{`+${String(artifacts.patch.counts.added)} / -${String(artifacts.patch.counts.removed)}`}</ValueRow>
        <ValueRow label={tr('Download')}>{artifacts.names.document}</ValueRow>
        <ValueRow label={tr('Preview')}>{artifacts.preview.join(' · ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live blocks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveblocks.tone)}>{liveblocks.headline}</Text>
        <ValueRow label={tr('Events')}>{liveblocks.events.ready?.type ?? '—'}</ValueRow>
        <ValueRow label={tr('Poll')}>{liveblocks.poll.tallies.map((t) => `${t.label} ${String(t.voters.length)}`).join(' · ') || '—'}</ValueRow>
        <ValueRow label={tr('Answered')}>{String(liveblocks.poll.answered)}</ValueRow>
        <ValueRow label={tr('Changes')}>{Object.keys(liveblocks.state.changes ?? {}).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Reconnect')}>{`${String(liveblocks.backoff.step4)} / ${String(liveblocks.backoff.capped)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Fenced blocks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(fencedblocks.tone)}>{fencedblocks.headline}</Text>
        <ValueRow label={tr('Chart')}>{`${fencedblocks.chart.kind} · ${fencedblocks.chart.title}`}</ValueRow>
        <ValueRow label={tr('Labels')}>{fencedblocks.chart.labels.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Point')}>{fencedblocks.point}</ValueRow>
        <ValueRow label={tr('Value')}>{fencedblocks.value.money}</ValueRow>
        <ValueRow label={tr('Code')}>{`${fencedblocks.code.label} · ${String(fencedblocks.code.lines.length)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Billing plans')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(billingplans.tone)}>{billingplans.headline}</Text>
        <ValueRow label={tr('Holds')}>{billingplans.holds.join(', ')}</ValueRow>
        <ValueRow label={tr('Paid')}>{billingplans.paid.plan ?? '—'}</ValueRow>
        <ValueRow label={tr('Offer')}>{billingplans.offer?.name ?? '—'}</ValueRow>
        <ValueRow label={tr('Discount')}>{billingplans.discount ? `${String(billingplans.discount.percent)}%` : '—'}</ValueRow>
        <ValueRow label={tr('Move')}>{billingplans.move.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('App shell')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appshell.tone)}>{appshell.headline}</Text>
        <ValueRow label={tr('Icons')}>{appshell.icons.join(', ')}</ValueRow>
        <ValueRow label={tr('Default')}>{`${appshell.defaultIcon} · ${appshell.phoneIcon}`}</ValueRow>
        <ValueRow label={tr('Made')}>{appshell.madeId}</ValueRow>
        <ValueRow label={tr('Pages')}>{appshell.pages.map((p) => p.id).slice(0, 6).join(', ')}</ValueRow>
        <ValueRow label={tr('Path')}>{appshell.paths.agent ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat notices')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatnotices.tone)}>{chatnotices.headline}</Text>
        <ValueRow label={tr('Notice')}>{chatnotices.notice?.kind ?? '—'}</ValueRow>
        <ValueRow label={tr('Routine')}>{chatnotices.routine ?? '—'}</ValueRow>
        <ValueRow label={tr('Handle')}>{chatnotices.handle ?? '—'}</ValueRow>
        <ValueRow label={tr('Settled')}>{chatnotices.settled.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Stopped')}>{chatnotices.stopped?.byName ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Storage and scopes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(storagescopes.tone)}>{storagescopes.headline}</Text>
        <ValueRow label={tr('Providers')}>{storagescopes.providers.join(', ')}</ValueRow>
        <ValueRow label={tr('Regions')}>{String(storagescopes.regions)}</ValueRow>
        <ValueRow label={tr('Groups')}>{String(storagescopes.groups.length)}</ValueRow>
        <ValueRow label={tr('Granted')}>{`${String(storagescopes.summary.granted)} / ${String(storagescopes.summary.total)}`}</ValueRow>
        <ValueRow label={tr('Bucket')}>{storagescopes.inputs.r2.bucket}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat reach')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatreach.tone)}>{chatreach.headline}</Text>
        <ValueRow label={tr('Usage')}>{`${chatreach.usage?.line.model ?? '—'} · ${String(chatreach.usage?.line.tokens ?? 0)}`}</ValueRow>
        <ValueRow label={tr('Topic')}>{chatreach.topicsOf.dev}</ValueRow>
        <ValueRow label={tr('Reach')}>{chatreach.reach.map((r) => r.handle).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Handoffs')}>{chatreach.handoffs.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Warnings')}>{chatreach.warnings.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Composer')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatcomposer.tone)}>{chatcomposer.headline}</Text>
        <ValueRow label={tr('References')}>{chatcomposer.parts.map((p) => p.text).join('')}</ValueRow>
        <ValueRow label={tr('Resolved')}>{chatcomposer.resolved?.id ?? '—'}</ValueRow>
        <ValueRow label={tr('Query')}>{chatcomposer.query?.query ?? '—'}</ValueRow>
        <ValueRow label={tr('Draft')}>{chatcomposer.drafts.refreshed?.text ?? '—'}</ValueRow>
        <ValueRow label={tr('Fold')}>{chatcomposer.fold ? `${String(chatcomposer.fold.more)} more` : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Usage limits')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(usagelimits.tone)}>{usagelimits.headline}</Text>
        <ValueRow label={tr('Pause')}>{usagelimits.pause ? `${usagelimits.pause.state} · ${String(usagelimits.pause.percent)}%` : '—'}</ValueRow>
        <ValueRow label={tr('Wait')}>{usagelimits.wait ? `${String(usagelimits.wait.count)} · ${usagelimits.wait.closed?.reason ?? '—'}` : '—'}</ValueRow>
        <ValueRow label={tr('Fix')}>{usagelimits.fix.budget ?? usagelimits.fix.model ?? '—'}</ValueRow>
        <ValueRow label={tr('Members')}>{usagelimits.members.full ? usagelimits.members.full.join(' / ') : '—'}</ValueRow>
        <ValueRow label={tr('Storage')}>{usagelimits.storage.level?.level ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Approval details')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvalwords.tone)}>{approvalwords.headline}</Text>
        <ValueRow label={tr('Reads')}>{String(approvalwords.reads.scope)}</ValueRow>
        <ValueRow label={tr('Letter')}>{approvalwords.letter?.subject ?? '—'}</ValueRow>
        <ValueRow label={tr('Values')}>{approvalwords.values.map(([label]) => label).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Waits for')}>{approvalwords.waits.group ?? '—'}</ValueRow>
        <ValueRow label={tr('Outcome')}>{approvalwords.outcome.covering}</ValueRow>
      </CardSection>

      <CardSection title={tr('Error facts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(errorfacts.tone)}>{errorfacts.headline}</Text>
        <ValueRow label={tr('Unreachable')}>{errorfacts.unreachable.map((code) => String(code)).join(', ')}</ValueRow>
        <ValueRow label={tr('Send')}>{`${String(errorfacts.send.waits)} · ${errorfacts.send.kept ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Fix')}>{errorfacts.fix.model ?? errorfacts.fix.key ?? '—'}</ValueRow>
        <ValueRow label={tr('Words')}>{errorfacts.words.reason ?? '—'}</ValueRow>
        <ValueRow label={tr('Flags')}>{errorfacts.flagged.fraud ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Computer setup')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(machinesetup.tone)}>{machinesetup.headline}</Text>
        <ValueRow label={tr('Code')}>{machinesetup.codes.formatted}</ValueRow>
        <ValueRow label={tr('Pair')}>{machinesetup.commands.pair}</ValueRow>
        <ValueRow label={tr('Location')}>{machinesetup.location.object ?? '—'}</ValueRow>
        <ValueRow label={tr('Folder')}>{machinesetup.folders.name}</ValueRow>
        <ValueRow label={tr('Disk')}>{machinesetup.storage ? `${String(machinesetup.storage.usedGb)} / ${String(machinesetup.storage.sizeGb)} GB` : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Lists and limits')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(listslimits.tone)}>{listslimits.headline}</Text>
        <ValueRow label={tr('Context')}>{listslimits.context.sizes.join(', ')}</ValueRow>
        <ValueRow label={tr('Within')}>{String(listslimits.context.within)}</ValueRow>
        <ValueRow label={tr('Fields')}>{Object.entries(listslimits.fields).map(([key, value]) => `${key} ${String(value ?? 0)}`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Mine')}>{listslimits.owners.split.mine.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Retry')}>{`${String(listslimits.retry.busy)} · ${String(listslimits.retry.delayProxy)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Audit rows')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(auditrows.tone)}>{auditrows.headline}</Text>
        <ValueRow label={tr('Shows')}>{auditrows.shows.join(', ')}</ValueRow>
        <ValueRow label={tr('About')}>{auditrows.row.hint ?? '—'}</ValueRow>
        <ValueRow label={tr('Where')}>{auditrows.row.where ?? '—'}</ValueRow>
        <ValueRow label={tr('Behind')}>{auditrows.behind.routine?.kind ?? '—'}</ValueRow>
        <ValueRow label={tr('Outcome')}>{auditrows.outcomes.refused?.key ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Skill links')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(skilllinks.tone)}>{skilllinks.headline}</Text>
        <ValueRow label={tr('Picked')}>{skilllinks.picks.all.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Repo')}>{skilllinks.link.repo}</ValueRow>
        <ValueRow label={tr('Hidden')}>{skilllinks.hidden?.connection ?? '—'}</ValueRow>
        <ValueRow label={tr('Update')}>{skilllinks.update.waiting ?? '—'}</ValueRow>
        <ValueRow label={tr('Changes')}>{skilllinks.changes.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent computer')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(computerentry.tone)}>{computerentry.headline}</Text>
        <ValueRow label={tr('Available')}>{computerentry.entry.available ?? '—'}</ValueRow>
        <ValueRow label={tr('Asks')}>{`${computerentry.entry.asks ?? '—'} · ${computerentry.entry.driving ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Cause')}>{computerentry.cause}</ValueRow>
        <ValueRow label={tr('Stage')}>{computerentry.surface.available}</ValueRow>
        <ValueRow label={tr('Kind')}>{computerentry.kinds.cloud}</ValueRow>
      </CardSection>

      <CardSection title={tr('Client vitals')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(clientvitals.tone)}>{clientvitals.headline}</Text>
        <ValueRow label={tr('Lag')}>{`${clientvitals.lag.p95 ?? '—'} / ${clientvitals.lag.max ?? '—'} ms`}</ValueRow>
        <ValueRow label={tr('Heap')}>{clientvitals.report.heap == null ? '—' : `${Math.round(clientvitals.report.heap / 1_048_576)} MB`}</ValueRow>
        <ValueRow label={tr('First rows')}>{clientvitals.marks.rows == null ? '—' : `${clientvitals.marks.rows} ms`}</ValueRow>
        <ValueRow label={tr('Startup')}>{clientvitals.startup.measured.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Platforms')}>{clientvitals.platforms.join(', ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Access levels')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(accesslevels.tone)}>{accesslevels.headline}</Text>
        <ValueRow label={tr('Levels')}>{accesslevels.levelList.join(', ')}</ValueRow>
        <ValueRow label={tr('Resources')}>{`${accesslevels.resources.connectors} / ${accesslevels.resources.builtins}`}</ValueRow>
        <ValueRow label={tr('GitHub')}>{accesslevels.levels.github}</ValueRow>
        <ValueRow label={tr('Files only')}>{accesslevels.words.sandboxRead}</ValueRow>
        <ValueRow label={tr('Next')}>{accesslevels.next.none}</ValueRow>
      </CardSection>

      <CardSection title={tr('App clients')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appclients.tone)}>{appclients.headline}</Text>
        <ValueRow label={tr('Server')}>{`${appclients.serverName} · ${appclients.tokenPlaceholder}`}</ValueRow>
        <ValueRow label={tr('Chat')}>{appclients.clients.chatNames.join(', ')}</ValueRow>
        <ValueRow label={tr('Code')}>{`${appclients.clients.code} · ${appclients.clients.codeNames[0] ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Claude Code')}>{appclients.commands.claudeCode}</ValueRow>
        <ValueRow label={tr('Cursor')}>{appclients.links.cursor}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent work')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentwork.tone)}>{agentwork.headline}</Text>
        <ValueRow label={tr('Working')}>{`${agentwork.line.working.text} · ${agentwork.line.working.time ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Helping')}>{agentwork.line.handing?.place?.name ?? '—'}</ValueRow>
        <ValueRow label={tr('Times')}>{`${agentwork.times.minutes ?? '—'} · ${agentwork.times.hours ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Returns')}>{agentwork.returns.faces.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Chip')}>{agentwork.thread.word}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent owners')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentowners.tone)}>{agentowners.headline}</Text>
        <ValueRow label={tr('Role')}>{`${agentowners.owner.role.kind} · ${agentowners.owner.role.id ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Split')}>{`${agentowners.split.can} / ${agentowners.split.cannot}`}</ValueRow>
        <ValueRow label={tr('Sectors')}>{`${agentowners.sectors.count} · ${agentowners.sectors.ungrouped}`}</ValueRow>
        <ValueRow label={tr('Outcome')}>{`${agentowners.outcome.done} · ${agentowners.outcome.partial}`}</ValueRow>
        <ValueRow label={tr('Owner set')}>{agentowners.said.setKey}</ValueRow>
      </CardSection>

      <CardSection title={tr('Approval review')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvalreview.tone)}>{approvalreview.headline}</Text>
        <ValueRow label={tr('Action')}>{`${approvalreview.kinds.merge.action} · ${approvalreview.kinds.merge.risk}`}</ValueRow>
        <ValueRow label={tr('Target')}>{approvalreview.target.repo ?? '—'}</ValueRow>
        <ValueRow label={tr('Warning')}>{approvalreview.warning.warning ?? '—'}</ValueRow>
        <ValueRow label={tr('Phase')}>{approvalreview.phase.asking ?? '—'}</ValueRow>
        <ValueRow label={tr('Change')}>{approvalreview.change.kind ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Machine outages')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(machineoutages.tone)}>{machineoutages.headline}</Text>
        <ValueRow label={tr('Computer')}>{`${machineoutages.notice.computer} · ${machineoutages.notice.tasks}`}</ValueRow>
        <ValueRow label={tr('Visible')}>{`${machineoutages.visible.count} · ${machineoutages.visible.first ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Targets')}>{`${machineoutages.targets.enabled} / ${machineoutages.targets.count}`}</ValueRow>
        <ValueRow label={tr('Default')}>{machineoutages.keys.default ?? '—'}</ValueRow>
        <ValueRow label={tr('Waits')}>{machineoutages.waits.offline ? 'offline' : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Routine view')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(routineview.tone)}>{routineview.headline}</Text>
        <ValueRow label={tr('Pixel')}>{`${routineview.pixels.first?.status ?? '—'} · ${routineview.pixels.count}`}</ValueRow>
        <ValueRow label={tr('Outcome')}>{routineview.outcomes.waiting.key}</ValueRow>
        <ValueRow label={tr('Fix')}>{routineview.fix.resume ?? '—'}</ValueRow>
        <ValueRow label={tr('Week')}>{routineview.health.week[0]?.key ?? '—'}</ValueRow>
        <ValueRow label={tr('Per day')}>{`${routineview.perDay.hourly} · ${routineview.perDay.cron}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Deletion')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(deletion.tone)}>{deletion.headline}</Text>
        <ValueRow label={tr('Banner')}>{deletion.deletion.banner}</ValueRow>
        <ValueRow label={tr('Deletable')}>{`${deletion.workspaces.deletable.count} · ${deletion.workspaces.other.count}`}</ValueRow>
        <ValueRow label={tr('Frozen')}>{deletion.settings.frozen ? 'yes' : 'no'}</ValueRow>
        <ValueRow label={tr('Proof')}>{deletion.proof.email}</ValueRow>
        <ValueRow label={tr('Ways')}>{deletion.ways.org.people}</ValueRow>
      </CardSection>

      <CardSection title={tr('Computer queue')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(computerqueue.tone)}>{computerqueue.headline}</Text>
        <ValueRow label={tr('Working')}>{`${computerqueue.queue.working} · ${computerqueue.queue.waiting}`}</ValueRow>
        <ValueRow label={tr('Purpose')}>{computerqueue.purpose.you.key}</ValueRow>
        <ValueRow label={tr('Left')}>{computerqueue.left.left?.key ?? '—'}</ValueRow>
        <ValueRow label={tr('All started')}>{computerqueue.allStarted == null ? '—' : `${computerqueue.allStarted} min`}</ValueRow>
        <ValueRow label={tr('Fan')}>{computerqueue.fan.out?.called ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent brain')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentbrain.tone)}>{agentbrain.headline}</Text>
        <ValueRow label={tr('Default')}>{agentbrain.defaultAutonomy}</ValueRow>
        <ValueRow label={tr('Setup')}>{agentbrain.setup.computer?.model ?? '—'}</ValueRow>
        <ValueRow label={tr('Now')}>{`${agentbrain.results.outcome.done} · ${agentbrain.results.outcome.missed}`}</ValueRow>
        <ValueRow label={tr('Start')}>{agentbrain.start.computer?.computer ?? '—'}</ValueRow>
        <ValueRow label={tr('Facts')}>{agentbrain.facts.list[2]?.text ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Long work')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(longwork.tone)}>{longwork.headline}</Text>
        <ValueRow label={tr('Working')}>{`${longwork.lines.working.key} · ${longwork.lines.working.values.minutes ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Duration')}>{longwork.duration.minutes.key}</ValueRow>
        <ValueRow label={tr('Waiting')}>{longwork.lines.asking.key}</ValueRow>
        <ValueRow label={tr('Status')}>{longwork.status.two.key}</ValueRow>
        <ValueRow label={tr('Blocked')}>{longwork.blocked.paused?.key ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Right hand')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(righthand.tone)}>{righthand.headline}</Text>
        <ValueRow label={tr('Name')}>{righthand.defaultName}</ValueRow>
        <ValueRow label={tr('Right hand')}>{righthand.flags.rightHand ? 'yes' : 'no'}</ValueRow>
        <ValueRow label={tr('Memory')}>{`${righthand.memory.length} · ${righthand.memory[0]?.items.length ?? 0}`}</ValueRow>
        <ValueRow label={tr('Yours')}>{righthand.mine.own?.kind ?? righthand.mine.key?.kind ?? '—'}</ValueRow>
        <ValueRow label={tr('Cards')}>{righthand.cards.connect[0] ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Onboarding')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(onboarding.tone)}>{onboarding.headline}</Text>
        <ValueRow label={tr('Presets')}>{onboarding.presets.map((preset) => preset.id).join(', ')}</ValueRow>
        <ValueRow label={tr('Step')}>{`${onboarding.rail.area.at} · ${onboarding.rail.celebrate.at}`}</ValueRow>
        <ValueRow label={tr('Count')}>{onboarding.count.agent?.join(' / ') ?? '—'}</ValueRow>
        <ValueRow label={tr('Phone')}>{onboarding.phone.open.at}</ValueRow>
        <ValueRow label={tr('Landing')}>{onboarding.landing.skipped}</ValueRow>
      </CardSection>

      <CardSection title={tr('Roles')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(rolesmatrix.tone)}>{rolesmatrix.headline}</Text>
        <ValueRow label={tr('Max')}>{`${rolesmatrix.limits.max} · ${rolesmatrix.limits.steps}`}</ValueRow>
        <ValueRow label={tr('Computers')}>{`${rolesmatrix.computers.level} / ${rolesmatrix.computers.base}`}</ValueRow>
        <ValueRow label={tr('Agents')}>{`${rolesmatrix.state.agents.own} · ${rolesmatrix.state.agents.level}`}</ValueRow>
        <ValueRow label={tr('Channels')}>{rolesmatrix.channels.kind}</ValueRow>
        <ValueRow label={tr('Order')}>{rolesmatrix.summary.order.join(', ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Audience')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(audience.tone)}>{audience.headline}</Text>
        <ValueRow label={tr('Mode')}>{audience.modes.join(', ')}</ValueRow>
        <ValueRow label={tr('People')}>{`${audience.audience.people.userIds.join(', ') || '—'} · ${audience.audience.people.roleIds.length}`}</ValueRow>
        <ValueRow label={tr('Can talk')}>{`${audience.flags.agent.canTalk} · ${audience.flags.agent.plan == null ? '—' : audience.flags.agent.plan}`}</ValueRow>
        <ValueRow label={tr('Call in')}>{audience.call.member ?? '—'}</ValueRow>
        <ValueRow label={tr('Hidden')}>{audience.hidden.length}</ValueRow>
      </CardSection>

      <CardSection title={tr('Timeline')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(timeline.tone)}>{timeline.headline}</Text>
        <ValueRow label={tr('Rows')}>{`${timeline.counts.rows} · ${timeline.counts.days} ${tr('Days')}`}</ValueRow>
        <ValueRow label={tr('Grouped')}>{`${timeline.keys.grouped} · ${timeline.keys.quoted} ${tr('Quoted')}`}</ValueRow>
        <ValueRow label={tr('Pending')}>{`${timeline.keys.pending} · ${timeline.keys.unshown} ${tr('Hidden')}`}</ValueRow>
        <ValueRow label={tr('Last')}>{timeline.posted.last ?? '—'}</ValueRow>
        <ValueRow label={tr('Order')}>{timeline.order.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Threads')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(threadranges.tone)}>{threadranges.headline}</Text>
        <ValueRow label={tr('Suggestion')}>{threadranges.suggested ? `${threadranges.suggested.first} → ${threadranges.suggested.last}` : '—'}</ValueRow>
        <ValueRow label={tr('Span')}>{threadranges.span}</ValueRow>
        <ValueRow label={tr('Selected')}>{`${threadranges.selection.count} · ${threadranges.selection.left.length} ${tr('Left out')}`}</ValueRow>
        <ValueRow label={tr('Hidden')}>{threadranges.hidden.length}</ValueRow>
        <ValueRow label={tr('Chips')}>{threadranges.threads.chips.join(', ')}</ValueRow>
        <ValueRow label={tr('Work')}>{`${threadranges.threads.work} · ${threadranges.title}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice notes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicenotes.tone)}>{voicenotes.headline}</Text>
        <ValueRow label={tr('Clip')}>{`${voicenotes.voice.clock} · ${voicenotes.voice.expired ? tr('Expired') : tr('Kept')}`}</ValueRow>
        <ValueRow label={tr('Typed')}>{`${voicenotes.parts.typed || '—'} · ${voicenotes.parts.words ? tr('Words') : tr('None')}`}</ValueRow>
        <ValueRow label={tr('Limits')}>{`${voicenotes.limits.minMs} – ${voicenotes.limits.maxMs} ms`}</ValueRow>
        <ValueRow label={tr('Wave')}>{`${voicenotes.wave.length} · ${voicenotes.checks.kept}x`}</ValueRow>
        <ValueRow label={tr('Store')}>{voicenotes.store.path}</ValueRow>
      </CardSection>

      <CardSection title={tr('Quotes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(quotepassages.tone)}>{quotepassages.headline}</Text>
        <ValueRow label={tr('Passage')}>{quotepassages.passage.split('\n')[0]}</ValueRow>
        <ValueRow label={tr('Inserted')}>{`${quotepassages.inserted.caret} · ${quotepassages.inserted.text.split('\n').length} ${tr('Lines')}`}</ValueRow>
        <ValueRow label={tr('Remembered')}>{`${quotepassages.remember.count} · ${quotepassages.remember.drafts} ${tr('Drafts')}`}</ValueRow>
        <ValueRow label={tr('Posted')}>{quotepassages.posted.length}</ValueRow>
        <ValueRow label={tr('Limits')}>{`${quotepassages.limits.maxQuotes} · ${quotepassages.limits.chars}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Channel refs')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(channelrefs.tone)}>{channelrefs.headline}</Text>
        <ValueRow label={tr('Names')}>{channelrefs.names.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Typing')}>{`#${channelrefs.query.query} · ${channelrefs.written.caret}`}</ValueRow>
        <ValueRow label={tr('Options')}>{channelrefs.options.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Stored')}>{channelrefs.stored ?? '—'}</ValueRow>
        <ValueRow label={tr('At')}>{channelrefs.at ? `${channelrefs.at.start} · ${channelrefs.at.name}` : '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Link pills')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(linkpills.tone)}>{linkpills.headline}</Text>
        <ValueRow label={tr('Address')}>{linkpills.pull?.text ?? '—'}</ValueRow>
        <ValueRow label={tr('Service')}>{`${linkpills.pull?.service ?? '—'} · ${linkpills.pull?.kind ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Repository')}>{linkpills.repo ?? '—'}</ValueRow>
        <ValueRow label={tr('Words')}>{`${linkpills.sheet ?? '—'} · ${linkpills.customer ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Limits')}>{`${linkpills.limits.services} · ${linkpills.limits.pages}`}</ValueRow>
        <ValueRow label={tr('Owner')}>{linkpills.checks.host}</ValueRow>
      </CardSection>

      <CardSection title={tr('Marks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(msgmarks.tone)}>{msgmarks.headline}</Text>
        <ValueRow label={tr('Unread')}>{`${msgmarks.totals.all} · ${msgmarks.totals.badge}`}</ValueRow>
        <ValueRow label={tr('Total')}>{`${msgmarks.totals.dms} ${tr('DMs')} · ${msgmarks.totals.mentions} ${tr('Mentions')}`}</ValueRow>
        <ValueRow label={tr('Threads')}>{`${msgmarks.threads.count} · ${msgmarks.threads.waiting} ${tr('Waiting')}`}</ValueRow>
        <ValueRow label={tr('Seen')}>{msgmarks.seen.id ?? '—'}</ValueRow>
        <ValueRow label={tr('Pins')}>{`${msgmarks.pins.thread.length} · ${msgmarks.pins.all}`}</ValueRow>
        <ValueRow label={tr('Title')}>{msgmarks.titles.first}</ValueRow>
      </CardSection>

      <CardSection title={tr('Consultations')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(consultations.tone)}>{consultations.headline}</Text>
        <ValueRow label={tr('Subject')}>{consultations.subject}</ValueRow>
        <ValueRow label={tr('Consulted')}>{`${consultations.consultations.length} · ${consultations.consultations.filter((one) => one.answered).length} ${tr('Answered')}`}</ValueRow>
        <ValueRow label={tr('Time')}>{`${consultations.times.live.key} ${consultations.times.live.time} · ${consultations.times.took.time}`}</ValueRow>
        <ValueRow label={tr('Preview')}>{consultations.preview}</ValueRow>
        <ValueRow label={tr('Limits')}>{`${consultations.limits.minutes} min · ${consultations.limits.subjectChars}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chart')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chartspec.tone)}>{chartspec.headline}</Text>
        <ValueRow label={tr('Spec')}>{`${chartspec.spec.title} · ${chartspec.spec.kind}`}</ValueRow>
        <ValueRow label={tr('Point')}>{chartspec.point}</ValueRow>
        <ValueRow label={tr('Values')}>{chartspec.values.join(' · ')}</ValueRow>
        <ValueRow label={tr('Table')}>{`${chartspec.table.header.join(' · ')} (${chartspec.table.rows.length})`}</ValueRow>
        <ValueRow label={tr('Segments')}>{`${chartspec.segments.length} · ${chartspec.shares.map((share) => `${Math.round(share * 100)}%`).join(' / ')}`}</ValueRow>
        <ValueRow label={tr('Number')}>{`${chartspec.number.value ?? '—'} · ${chartspec.number.delta ?? '—'}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Choice card')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(choicecards.tone)}>{choicecards.headline}</Text>
        <ValueRow label={tr('Letters')}>{choicecards.letters.join(' ')}</ValueRow>
        <ValueRow label={tr('Step')}>{`${choicecards.first.step} / ${choicecards.questions.length}`}</ValueRow>
        <ValueRow label={tr('Picks')}>{choicecards.second.picks.map((pick) => (pick == null ? '—' : pick)).join(' · ')}</ValueRow>
        <ValueRow label={tr('Summary')}>{choicecards.summary.map((row) => `${row.letter} ${row.label}`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Reply')}>{`${choicecards.reply.rows?.length ?? 0} · ${choicecards.reply.line.replace('\n', ' / ')}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Recents')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(recents.tone)}>{recents.headline}</Text>
        <ValueRow label={tr('Places')}>{recents.places.map((place) => place.name).join(' · ') || '—'}</ValueRow>
        <ValueRow label={tr('Visit')}>{`${recents.visit.told.join(' · ') || '—'} · ${recents.visit.again ? tr('Again') : tr('Once')}`}</ValueRow>
        <ValueRow label={tr('Load')}>{recents.conversations.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Sidebar')}>{`${recents.sidebar.recent.length} · ${recents.list.all.join(', ')}`}</ValueRow>
        <ValueRow label={tr('Target')}>{recents.target.path}</ValueRow>
      </CardSection>

      <CardSection title={tr('Message length')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(msglength.tone)}>{msglength.headline}</Text>
        <ValueRow label={tr('Limits')}>{`${msglength.limits.max} · ${Math.round(msglength.limits.near * 100)}%`}</ValueRow>
        <ValueRow label={tr('Counted')}>{`${msglength.sizes.counted} · ${msglength.sizes.tooLong.filter(Boolean).length} ${tr('Too long')}`}</ValueRow>
        <ValueRow label={tr('Clipped')}>{msglength.long.clipped ?? '—'}</ValueRow>
        <ValueRow label={tr('Whole')}>{msglength.shown.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Answers')}>{msglength.answers.afterMine.join(', ') || '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Scopes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(scopegroups.tone)}>{scopegroups.headline}</Text>
        <ValueRow label={tr('Groups')}>{scopegroups.groups.map((group) => group.name).join(' · ')}</ValueRow>
        <ValueRow label={tr('Granted')}>{`${scopegroups.summary.granted} / ${scopegroups.summary.total} · ${scopegroups.summary.connectors}`}</ValueRow>
        <ValueRow label={tr('Gated')}>{scopegroups.summary.rows.flatMap((row) => row.gated).join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Brands')}>{scopegroups.brands.join(' · ')}</ValueRow>
        <ValueRow label={tr('Grant')}>{scopegroups.keys.grant}</ValueRow>
      </CardSection>

      <CardSection title={tr('Guards')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(guards.tone)}>{guards.headline}</Text>
        <ValueRow label={tr('Redirect')}>{guards.redirects.ok ?? '—'}</ValueRow>
        <ValueRow label={tr('Refused')}>{[guards.redirects.open, guards.redirects.control, guards.redirects.backslash].filter(Boolean).length}</ValueRow>
        <ValueRow label={tr('Sign in')}>{guards.signin.path}</ValueRow>
        <ValueRow label={tr('Leads')}>{guards.signin.invite ? `${guards.signin.invite.kind} ${guards.signin.invite.value}` : '—'}</ValueRow>
        <ValueRow label={tr('Workspace')}>{`${guards.workspaces.landing.kind} · ${guards.workspaces.joining ?? '—'}`}</ValueRow>
        <ValueRow label={tr('Proofs')}>{`${guards.limits.proofChars} · ${guards.proofs.token ? tr('Valid') : tr('None')}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Table')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(tablecells.tone)}>{tablecells.headline}</Text>
        <ValueRow label={tr('Columns')}>{tablecells.kinds.join(' · ')}</ValueRow>
        <ValueRow label={tr('Cell')}>{`${tablecells.read.text} · ${tablecells.read.link ? tr('Link') : tr('Text')}`}</ValueRow>
        <ValueRow label={tr('Site')}>{tablecells.sites.github ?? '—'}</ValueRow>
        <ValueRow label={tr('Preview')}>{`${tablecells.limits.preview} · ${tablecells.limits.previewed}`}</ValueRow>
        <ValueRow label={tr('Clipboard')}>{tablecells.tsv.split('\n')[0]}</ValueRow>
      </CardSection>

      <CardSection title={tr('Message refs')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(msrefs.tone)}>{msrefs.headline}</Text>
        <ValueRow label={tr('Link')}>{msrefs.paths.thread}</ValueRow>
        <ValueRow label={tr('Quote')}>{msrefs.excerpt.short}</ValueRow>
        <ValueRow label={tr('Reply')}>{`${msrefs.reply.author} ${msrefs.reply.name} · ${msrefs.reply.media ?? '—'}`}</ValueRow>
        <ValueRow label={tr('File')}>{msrefs.paths.file}</ValueRow>
        <ValueRow label={tr('Keys')}>{`${msrefs.keys.length} · ${msrefs.links.bad}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Retries')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(retries.tone)}>{retries.headline}</Text>
        <ValueRow label={tr('Steps')}>{retries.steps.map((step) => `${Math.round(step / 100) / 10}s`).join(' · ')}</ValueRow>
        <ValueRow label={tr('Tries')}>{`${retries.limits.busy} · ${retries.limits.restart}`}</ValueRow>
        <ValueRow label={tr('Reason')}>{retries.reasons.reason}</ValueRow>
        <ValueRow label={tr('Wait')}>{`${retries.waits.join(' · ')} ms`}</ValueRow>
        <ValueRow label={tr('Kinds')}>{retries.kinds.join(' · ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Power')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(powerlid.tone)}>{powerlid.headline}</Text>
        <ValueRow label={tr('State')}>{powerlid.state}</ValueRow>
        <ValueRow label={tr('Battery')}>{powerlid.battery == null ? '—' : `${powerlid.battery}%`}</ValueRow>
        <ValueRow label={tr('Rule')}>{powerlid.rule ? tr('Installed') : tr('None')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Tailnet')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(tailnet.tone)}>{tailnet.headline}</Text>
        <ValueRow label={tr('Hosts')}>{String(tailnet.hosts)}</ValueRow>
        <ValueRow label={tr('Tailnet')}>{String(tailnet.tailnet)}</ValueRow>
        <ValueRow label={tr('DNS')}>{tailnet.dns}</ValueRow>
      </CardSection>

      <CardSection title={tr('Free day')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(freeday.tone)}>{freeday.headline}</Text>
        <ValueRow label={tr('State')}>{freeday.state}</ValueRow>
        <ValueRow label={tr('Bots')}>{String(freeday.bots)}</ValueRow>
        <ValueRow label={tr('Minutes left')}>{String(freeday.left)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Teach mode')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(teachsteps.tone)}>{teachsteps.headline}</Text>
        <ValueRow label={tr('Steps')}>{String(teachsteps.steps)}</ValueRow>
        <ValueRow label={tr('Shots')}>{String(teachsteps.shots)}</ValueRow>
        <ValueRow label={tr('Place')}>{teachsteps.place}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent profiles')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentprofiles.tone)}>{agentprofiles.headline}</Text>
        <ValueRow label={tr('Profiles')}>{String(agentprofiles.profiles)}</ValueRow>
        <ValueRow label={tr('Claude')}>{String(agentprofiles.claude)}</ValueRow>
        <ValueRow label={tr('Slug')}>{agentprofiles.slug}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat search')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(msgsearch.tone)}>{msgsearch.headline}</Text>
        <ValueRow label={tr('Hits')}>{String(msgsearch.hits)}</ValueRow>
        <ValueRow label={tr('Words')}>{String(msgsearch.words)}</ValueRow>
        <ValueRow label={tr('Excerpt')}>{msgsearch.snippet}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice text')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(voicetext.tone)}>{voicetext.headline}</Text>
        <ValueRow label={tr('Words')}>{String(voicetext.words)}</ValueRow>
        <ValueRow label={tr('Seconds')}>{String(voicetext.seconds)}</ValueRow>
        <ValueRow label={tr('Spoken')}>{voicetext.spoken}</ValueRow>
      </CardSection>

      <CardSection title={tr('Document blocks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(docblocks.tone)}>{docblocks.headline}</Text>
        <ValueRow label={tr('Blocks')}>{String(docblocks.blocks)}</ValueRow>
        <ValueRow label={tr('Charts')}>{String(docblocks.charts)}</ValueRow>
        <ValueRow label={tr('Images')}>{String(docblocks.images)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Slide layout')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(slidelayout.tone)}>{slidelayout.headline}</Text>
        <ValueRow label={tr('Slides')}>{String(slidelayout.slides)}</ValueRow>
        <ValueRow label={tr('Visuals')}>{String(slidelayout.visuals)}</ValueRow>
        <ValueRow label={tr('Kind')}>{slidelayout.kind}</ValueRow>
      </CardSection>

      <CardSection title={tr('Side threads')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sidethreads.tone)}>{sidethreads.headline}</Text>
        <ValueRow label={tr('Threads')}>{String(sidethreads.threads)}</ValueRow>
        <ValueRow label={tr('Live')}>{String(sidethreads.live)}</ValueRow>
        <ValueRow label={tr('Roll-up')}>{sidethreads.rollUp}</ValueRow>
      </CardSection>

      <CardSection title={tr('Document sheets')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(docsheets.tone)}>{docsheets.headline}</Text>
        <ValueRow label={tr('Sheets')}>{String(docsheets.sheets)}</ValueRow>
        <ValueRow label={tr('Rows')}>{String(docsheets.rows)}</ValueRow>
        <ValueRow label={tr('Sheet')}>{docsheets.name}</ValueRow>
      </CardSection>

      <CardSection title={tr('Work notes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(worknotes.tone)}>{worknotes.headline}</Text>
        <ValueRow label={tr('Sent')}>{String(worknotes.sent)}</ValueRow>
        <ValueRow label={tr('Left')}>{String(worknotes.left)}</ValueRow>
        <ValueRow label={tr('Last')}>{worknotes.note}</ValueRow>
      </CardSection>

      <CardSection title={tr('Documents')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(docmake.tone)}>{docmake.headline}</Text>
        <ValueRow label={tr('Made')}>{String(docmake.made)}</ValueRow>
        <ValueRow label={tr('Images')}>{String(docmake.images)}</ValueRow>
        <ValueRow label={tr('Name')}>{docmake.name}</ValueRow>
      </CardSection>

      <CardSection title={tr('Morning digest')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(todaydigest.tone)}>{todaydigest.headline}</Text>
        <ValueRow label={tr('Needs you')}>{String(todaydigest.needs)}</ValueRow>
        <ValueRow label={tr('Finished')}>{String(todaydigest.done)}</ValueRow>
        <ValueRow label={tr('Day')}>{todaydigest.day}</ValueRow>
      </CardSection>

      <CardSection title={tr('Hand-offs')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(handoffs.tone)}>{handoffs.headline}</Text>
        <ValueRow label={tr('Hops')}>{String(handoffs.hops)}</ValueRow>
        <ValueRow label={tr('Bots')}>{String(handoffs.bots)}</ValueRow>
        <ValueRow label={tr('Paused')}>{handoffs.paused ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Chat goals')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(chatgoals.tone)}>{chatgoals.headline}</Text>
        <ValueRow label={tr('Goals')}>{String(chatgoals.goals)}</ValueRow>
        <ValueRow label={tr('Active')}>{String(chatgoals.active)}</ValueRow>
        <ValueRow label={tr('Used')}>{`${chatgoals.percent}%`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Usage sources')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(usagesources.tone)}>{usagesources.headline}</Text>
        <ValueRow label={tr('Sources')}>{String(usagesources.sources)}</ValueRow>
        <ValueRow label={tr('Logs')}>{String(usagesources.logs)}</ValueRow>
        <ValueRow label={tr('Databases')}>{String(usagesources.databases)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Usage databases')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(usagedb.tone)}>{usagedb.headline}</Text>
        <ValueRow label={tr('Rows')}>{String(usagedb.rows)}</ValueRow>
        <ValueRow label={tr('Databases')}>{String(usagedb.databases)}</ValueRow>
        <ValueRow label={tr('File')}>{usagedb.database}</ValueRow>
      </CardSection>

      <CardSection title={tr('Usage logs')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(usagelogs.tone)}>{usagelogs.headline}</Text>
        <ValueRow label={tr('Models')}>{String(usagelogs.models)}</ValueRow>
        <ValueRow label={tr('Tokens')}>{String(usagelogs.tokens)}</ValueRow>
        <ValueRow label={tr('Cost')}>{`$${usagelogs.cost.toFixed(2)}`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone push')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(phonepush.tone)}>{phonepush.headline}</Text>
        <ValueRow label={tr('Devices')}>{String(phonepush.devices)}</ValueRow>
        <ValueRow label={tr('Queue')}>{String(phonepush.queue)}</ValueRow>
        <ValueRow label={tr('Collapse')}>{phonepush.collapse}</ValueRow>
      </CardSection>

      <CardSection title={tr('Notifications')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(osnotices.tone)}>{osnotices.headline}</Text>
        <ValueRow label={tr('Access')}>{osnotices.access}</ValueRow>
        <ValueRow label={tr('Channel')}>{osnotices.channel}</ValueRow>
        <ValueRow label={tr('Counter')}>{String(osnotices.seq)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Logins')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(loginscopes.tone)}>{loginscopes.headline}</Text>
        <ValueRow label={tr('Mode')}>{loginscopes.mode}</ValueRow>
        <ValueRow label={tr('Members')}>{String(loginscopes.members)}</ValueRow>
        <ValueRow label={tr('Scope')}>{loginscopes.scope}</ValueRow>
      </CardSection>

      <CardSection title={tr('Plan limits')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(planlimits.tone)}>{planlimits.headline}</Text>
        <ValueRow label={tr('Windows')}>{String(planlimits.windows)}</ValueRow>
        <ValueRow label={tr('Agents')}>{String(planlimits.agents)}</ValueRow>
        <ValueRow label={tr('State')}>{planlimits.state}</ValueRow>
      </CardSection>

      <CardSection title={tr('Files')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(filestore.tone)}>{filestore.headline}</Text>
        <ValueRow label={tr('Files')}>{String(filestore.files)}</ValueRow>
        <ValueRow label={tr('Pages')}>{String(filestore.pages)}</ValueRow>
        <ValueRow label={tr('Name')}>{filestore.name}</ValueRow>
      </CardSection>

      <CardSection title={tr('Skills')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(skilllibrary.tone)}>{skilllibrary.headline}</Text>
        <ValueRow label={tr('Skills')}>{String(skilllibrary.skills)}</ValueRow>
        <ValueRow label={tr('Taught')}>{String(skilllibrary.taught)}</ValueRow>
        <ValueRow label={tr('Slug')}>{skilllibrary.slug}</ValueRow>
      </CardSection>

      <CardSection title={tr('ACP registry')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(acpregistry.tone)}>{acpregistry.headline}</Text>
        <ValueRow label={tr('Install')}>{acpregistry.kind}</ValueRow>
        <ValueRow label={tr('Agents')}>{String(acpregistry.agents)}</ValueRow>
        <ValueRow label={tr('Package')}>{acpregistry.packagename}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent cursor')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentcursor.tone)}>{agentcursor.headline}</Text>
        <ValueRow label={tr('Support')}>{agentcursor.support}</ValueRow>
        <ValueRow label={tr('Glide')}>{String(agentcursor.glide)}</ValueRow>
        <ValueRow label={tr('Reaction')}>{agentcursor.reaction}</ValueRow>
      </CardSection>

      <CardSection title={tr('Telegram')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(telegramshared.tone)}>{telegramshared.headline}</Text>
        <ValueRow label={tr('Channels')}>{String(telegramshared.channels)}</ValueRow>
        <ValueRow label={tr('Allowed')}>{String(telegramshared.allowed)}</ValueRow>
        <ValueRow label={tr('Updates')}>{String(telegramshared.updates)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Bot bundle')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(botbundle.tone)}>{botbundle.headline}</Text>
        <ValueRow label={tr('Threads')}>{String(botbundle.threads)}</ValueRow>
        <ValueRow label={tr('Files')}>{String(botbundle.files)}</ValueRow>
        <ValueRow label={tr('Parts')}>{botbundle.words}</ValueRow>
      </CardSection>

      <CardSection title={tr('Backup file')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(backupfile.tone)}>{backupfile.headline}</Text>
        <ValueRow label={tr('Frames')}>{String(backupfile.frames)}</ValueRow>
        <ValueRow label={tr('Paths')}>{String(backupfile.paths)}</ValueRow>
        <ValueRow label={tr('Safe')}>{backupfile.safe}</ValueRow>
      </CardSection>

      <CardSection title={tr('Backups')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(backups.tone)}>{backups.headline}</Text>
        <ValueRow label={tr('Candidates')}>{String(backups.candidates)}</ValueRow>
        <ValueRow label={tr('Picked')}>{backups.picked}</ValueRow>
        <ValueRow label={tr('Blocked')}>{backups.blocked ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Bot screens')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(botscreens.tone)}>{botscreens.headline}</Text>
        <ValueRow label={tr('Screens')}>{String(botscreens.screens)}</ValueRow>
        <ValueRow label={tr('Awake')}>{String(botscreens.awake)}</ValueRow>
        <ValueRow label={tr('Watchers')}>{String(botscreens.watchers)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent setup')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentsetup.tone)}>{agentsetup.headline}</Text>
        <ValueRow label={tr('State')}>{agentsetup.state}</ValueRow>
        <ValueRow label={tr('Attempt')}>{String(agentsetup.attempt)}</ValueRow>
        <ValueRow label={tr('Progress')}>{String(agentsetup.progress)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Agent input')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agentinput.tone)}>{agentinput.headline}</Text>
        <ValueRow label={tr('Kind')}>{agentinput.kind}</ValueRow>
        <ValueRow label={tr('Fields')}>{String(agentinput.fields)}</ValueRow>
        <ValueRow label={tr('Options')}>{String(agentinput.options)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Characters')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(characters.tone)}>{characters.headline}</Text>
        <ValueRow label={tr('Count')}>{String(characters.count)}</ValueRow>
        <ValueRow label={tr('Room')}>{String(characters.room)}</ValueRow>
        <ValueRow label={tr('Agent')}>{characters.agent}</ValueRow>
      </CardSection>

      <CardSection title={tr('Update resume')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(updateresume.tone)}>{updateresume.headline}</Text>
        <ValueRow label={tr('Verdict')}>{updateresume.verdict}</ValueRow>
        <ValueRow label={tr('Queued')}>{String(updateresume.queued)}</ValueRow>
        <ValueRow label={tr('Threads')}>{String(updateresume.threads)}</ValueRow>
      </CardSection>

      <CardSection title={tr('App update')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appupdate.tone)}>{appupdate.headline}</Text>
        <ValueRow label={tr('State')}>{appupdate.state}</ValueRow>
        <ValueRow label={tr('Percent')}>{String(appupdate.percent)}</ValueRow>
        <ValueRow label={tr('Version')}>{appupdate.version}</ValueRow>
      </CardSection>

      <CardSection title={tr('Cloud export')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cloudexport.tone)}>{cloudexport.headline}</Text>
        <ValueRow label={tr('Entries')}>{String(cloudexport.entries)}</ValueRow>
        <ValueRow label={tr('Method')}>{String(cloudexport.method)}</ValueRow>
        <ValueRow label={tr('CRC')}>{String(cloudexport.crc)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mochi geometry')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mochigeometry.tone)}>{mochigeometry.headline}</Text>
        <ValueRow label={tr('Eyes')}>{String(mochigeometry.eyes)}</ValueRow>
        <ValueRow label={tr('Radius')}>{String(mochigeometry.radius)}</ValueRow>
        <ValueRow label={tr('Points')}>{String(mochigeometry.points)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Device login')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(devicelogin.tone)}>{devicelogin.headline}</Text>
        <ValueRow label={tr('State')}>{devicelogin.state}</ValueRow>
        <ValueRow label={tr('Code')}>{devicelogin.code}</ValueRow>
        <ValueRow label={tr('URL')}>{devicelogin.url}</ValueRow>
      </CardSection>

      <CardSection title={tr('Apps directory')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appsdir.tone)}>{appsdir.headline}</Text>
        <ValueRow label={tr('Listed')}>{String(appsdir.listed)}</ValueRow>
        <ValueRow label={tr('Unlisted')}>{String(appsdir.unlisted)}</ValueRow>
        <ValueRow label={tr('Reason')}>{appsdir.reason}</ValueRow>
      </CardSection>

      <CardSection title={tr('Cloud pages')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cloudpages.tone)}>{cloudpages.headline}</Text>
        <ValueRow label={tr('Pages')}>{String(cloudpages.pages)}</ValueRow>
        <ValueRow label={tr('Hash')}>{cloudpages.hash}</ValueRow>
        <ValueRow label={tr('Sealed')}>{cloudpages.sealed ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Cloud files')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cloudfiles.tone)}>{cloudfiles.headline}</Text>
        <ValueRow label={tr('Copies')}>{String(cloudfiles.copies)}</ValueRow>
        <ValueRow label={tr('Size')}>{cloudfiles.size}</ValueRow>
        <ValueRow label={tr('Budget')}>{cloudfiles.budget}</ValueRow>
      </CardSection>

      <CardSection title={tr('Analytics')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(analytics.tone)}>{analytics.headline}</Text>
        <ValueRow label={tr('Queued')}>{String(analytics.queued)}</ValueRow>
        <ValueRow label={tr('Flush at')}>{String(analytics.flush)}</ValueRow>
        <ValueRow label={tr('Line')}>{analytics.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Launch credit')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(credit.tone)}>{credit.headline}</Text>
        <ValueRow label={tr('State')}>{credit.state}</ValueRow>
        <ValueRow label={tr('Line')}>{credit.line}</ValueRow>
        <ValueRow label={tr('Models')}>{String(credit.models)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mail plan')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mailplan.tone)}>{mailplan.headline}</Text>
        <ValueRow label={tr('Phase')}>{mailplan.phase}</ValueRow>
        <ValueRow label={tr('Status')}>{mailplan.status}</ValueRow>
        <ValueRow label={tr('Run')}>{mailplan.run}</ValueRow>
      </CardSection>

      <CardSection title={tr('Ogg/Opus')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(ogg.tone)}>{ogg.headline}</Text>
        <ValueRow label={tr('Packets')}>{String(ogg.packets)}</ValueRow>
        <ValueRow label={tr('Pages')}>{String(ogg.pages)}</ValueRow>
        <ValueRow label={tr('Duration (ms)')}>{String(ogg.ms)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Cloud cache')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cloudcache.tone)}>{cloudcache.headline}</Text>
        <ValueRow label={tr('Keys')}>{String(cloudcache.keys)}</ValueRow>
        <ValueRow label={tr('Pruned')}>{String(cloudcache.pruned)}</ValueRow>
        <ValueRow label={tr('File')}>{cloudcache.file}</ValueRow>
      </CardSection>

      <CardSection title={tr('Diff card')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(diffcard.tone)}>{diffcard.headline}</Text>
        <ValueRow label={tr('File')}>{diffcard.file}</ValueRow>
        <ValueRow label={tr('Added')}>{String(diffcard.added)}</ValueRow>
        <ValueRow label={tr('Removed')}>{String(diffcard.removed)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Auth return')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(authreturn.tone)}>{authreturn.headline}</Text>
        <ValueRow label={tr('Port')}>{String(authreturn.port)}</ValueRow>
        <ValueRow label={tr('Path')}>{authreturn.path}</ValueRow>
        <ValueRow label={tr('Hosts')}>{String(authreturn.hosts)}</ValueRow>
      </CardSection>

      <CardSection title={tr('PCM audio')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pcmaudio.tone)}>{pcmaudio.headline}</Text>
        <ValueRow label={tr('Header')}>{String(pcmaudio.header)}</ValueRow>
        <ValueRow label={tr('Rate')}>{String(pcmaudio.rate)}</ValueRow>
        <ValueRow label={tr('Duration')}>{String(pcmaudio.duration)}</ValueRow>
      </CardSection>

      <CardSection title={tr('MCP bridge')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mcpbridge.tone)}>{mcpbridge.headline}</Text>
        <ValueRow label={tr('Keys')}>{String(mcpbridge.keys)}</ValueRow>
        <ValueRow label={tr('Port')}>{String(mcpbridge.port)}</ValueRow>
        <ValueRow label={tr('Apps')}>{mcpbridge.apps}</ValueRow>
      </CardSection>

      <CardSection title={tr('App accounts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appaccounts.tone)}>{appaccounts.headline}</Text>
        <ValueRow label={tr('Accounts')}>{String(appaccounts.accounts)}</ValueRow>
        <ValueRow label={tr('Default')}>{appaccounts.default}</ValueRow>
        <ValueRow label={tr('Text')}>{appaccounts.text}</ValueRow>
      </CardSection>

      <CardSection title={tr('Live frames')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveframes.tone)}>{liveframes.headline}</Text>
        <ValueRow label={tr('Tiers')}>{String(liveframes.tiers)}</ValueRow>
        <ValueRow label={tr('Start')}>{String(liveframes.start)}</ValueRow>
        <ValueRow label={tr('Line')}>{liveframes.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Calendar detail')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(calendardetail.tone)}>{calendardetail.headline}</Text>
        <ValueRow label={tr('Bookings')}>{String(calendardetail.bookings)}</ValueRow>
        <ValueRow label={tr('Day')}>{calendardetail.day}</ValueRow>
        <ValueRow label={tr('Range')}>{calendardetail.range}</ValueRow>
      </CardSection>

      <CardSection title={tr("What's new")}>
        <Text size="subheadline" weight="semibold" tone={toneOf(whatsnewview.tone)}>{whatsnewview.headline}</Text>
        <ValueRow label={tr('Items')}>{String(whatsnewview.items)}</ValueRow>
        <ValueRow label={tr('Stat')}>{whatsnewview.stat}</ValueRow>
        <ValueRow label={tr('Button')}>{whatsnewview.button}</ValueRow>
      </CardSection>

      <CardSection title={tr('Forge card')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(forgecard.tone)}>{forgecard.headline}</Text>
        <ValueRow label={tr('Providers')}>{String(forgecard.providers)}</ValueRow>
        <ValueRow label={tr('Section')}>{forgecard.section}</ValueRow>
        <ValueRow label={tr('Refresh')}>{forgecard.refresh}</ValueRow>
      </CardSection>

      <CardSection title={tr('Integration cards')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(integrationcards.tone)}>{integrationcards.headline}</Text>
        <ValueRow label={tr('Integrations')}>{String(integrationcards.integrations)}</ValueRow>
        <ValueRow label={tr('Status')}>{integrationcards.label}</ValueRow>
        <ValueRow label={tr('Data key')}>{integrationcards.key}</ValueRow>
      </CardSection>

      <CardSection title={tr('Flow')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(flow.tone)}>{flow.headline}</Text>
        <ValueRow label={tr('Keys')}>{String(flow.keys)}</ValueRow>
        <ValueRow label={tr('Key id')}>{flow.id}</ValueRow>
        <ValueRow label={tr('Clock')}>{flow.clock}</ValueRow>
      </CardSection>

      <CardSection title={tr('View rules')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(viewrules.tone)}>{viewrules.headline}</Text>
        <ValueRow label={tr('Views')}>{String(viewrules.views)}</ValueRow>
        <ValueRow label={tr('Ticker')}>{viewrules.ticker ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Amber')}>{viewrules.tone_color}</ValueRow>
      </CardSection>

      <CardSection title={tr('Desktop frames')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(desktopframes.tone)}>{desktopframes.headline}</Text>
        <ValueRow label={tr('Draw')}>{String(desktopframes.draw)}</ValueRow>
        <ValueRow label={tr('Awake')}>{String(desktopframes.awake)}</ValueRow>
        <ValueRow label={tr('Asleep')}>{String(desktopframes.asleep)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Hub themes')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(hubthemes.tone)}>{hubthemes.headline}</Text>
        <ValueRow label={tr('Themes')}>{String(hubthemes.themes)}</ValueRow>
        <ValueRow label={tr('Cast')}>{String(hubthemes.cast)}</ValueRow>
        <ValueRow label={tr('Color')}>{hubthemes.color}</ValueRow>
      </CardSection>

      <CardSection title={tr('Fonts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(fonts.tone)}>{fonts.headline}</Text>
        <ValueRow label={tr('Families')}>{String(fonts.families)}</ValueRow>
        <ValueRow label={tr('Windows')}>{String(fonts.windows)}</ValueRow>
        <ValueRow label={tr('Linux')}>{String(fonts.linux)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Upload canvas')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(uploadcanvas.tone)}>{uploadcanvas.headline}</Text>
        <ValueRow label={tr('Chips')}>{String(uploadcanvas.chips)}</ValueRow>
        <ValueRow label={tr('Button')}>{uploadcanvas.button}</ValueRow>
        <ValueRow label={tr('Right')}>{String(uploadcanvas.right)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Plan pills')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(planpills.tone)}>{planpills.headline}</Text>
        <ValueRow label={tr('Pills')}>{String(planpills.pills)}</ValueRow>
        <ValueRow label={tr('View')}>{planpills.view}</ValueRow>
        <ValueRow label={tr('Mode')}>{planpills.mode}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mini bots')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(minibots.tone)}>{minibots.headline}</Text>
        <ValueRow label={tr('Minis')}>{String(minibots.minis)}</ValueRow>
        <ValueRow label={tr('Body')}>{String(minibots.body)}</ValueRow>
        <ValueRow label={tr('Canvas')}>{String(minibots.canvas)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Ticker')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(ticker.tone)}>{ticker.headline}</Text>
        <ValueRow label={tr('Rows')}>{String(ticker.rows)}</ValueRow>
        <ValueRow label={tr('Queue')}>{String(ticker.queue)}</ValueRow>
        <ValueRow label={tr('Progress')}>{String(ticker.progress)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone recap')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(recapphone.tone)}>{recapphone.headline}</Text>
        <ValueRow label={tr('Week')}>{recapphone.week}</ValueRow>
        <ValueRow label={tr('Sessions')}>{recapphone.sessions}</ValueRow>
        <ValueRow label={tr('Top agent')}>{recapphone.agent}</ValueRow>
      </CardSection>

      <CardSection title={tr('Share card')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sharecard.tone)}>{sharecard.headline}</Text>
        <ValueRow label={tr('Canvas')}>{`${sharecard.width}×${sharecard.height}`}</ValueRow>
        <ValueRow label={tr('Badges')}>{String(sharecard.badges)}</ValueRow>
        <ValueRow label={tr('Week')}>{sharecard.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Frames')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(frames.tone)}>{frames.headline}</Text>
        <ValueRow label={tr('Viewport')}>{frames.viewport}</ValueRow>
        <ValueRow label={tr('On screen')}>{frames.onscreen ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Gate')}>{frames.gate}</ValueRow>
      </CardSection>

      <CardSection title={tr('Sounds')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(sounds.tone)}>{sounds.headline}</Text>
        <ValueRow label={tr('Sounds')}>{String(sounds.sounds)}</ValueRow>
        <ValueRow label={tr('Mochi')}>{String(sounds.mochi)}</ValueRow>
        <ValueRow label={tr('Volume')}>{String(sounds.volume)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Subscriptions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(subscriptions.tone)}>{subscriptions.headline}</Text>
        <ValueRow label={tr('On')}>{String(subscriptions.on)}</ValueRow>
        <ValueRow label={tr('Ready')}>{String(subscriptions.ready)}</ValueRow>
        <ValueRow label={tr('Chip')}>{subscriptions.chip}</ValueRow>
      </CardSection>

      <CardSection title={tr('Upload sequence')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(uploadseq.tone)}>{uploadseq.headline}</Text>
        <ValueRow label={tr('Phase')}>{uploadseq.phase}</ValueRow>
        <ValueRow label={tr('Progress')}>{String(uploadseq.progress)}</ValueRow>
        <ValueRow label={tr('Markers')}>{String(uploadseq.markers)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Key combos')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(keycombos.tone)}>{keycombos.headline}</Text>
        <ValueRow label={tr('Max')}>{String(keycombos.max)}</ValueRow>
        <ValueRow label={tr('Combo')}>{keycombos.combo}</ValueRow>
        <ValueRow label={tr('Mask')}>{String(keycombos.mask)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Calendar')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(calendar.tone)}>{calendar.headline}</Text>
        <ValueRow label={tr('Bookings')}>{String(calendar.bookings)}</ValueRow>
        <ValueRow label={tr('Day')}>{calendar.day}</ValueRow>
        <ValueRow label={tr('Next')}>{calendar.next}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pill colors')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pillcolors.tone)}>{pillcolors.headline}</Text>
        <ValueRow label={tr('Palette')}>{String(pillcolors.palette)}</ValueRow>
        <ValueRow label={tr('Color')}>{pillcolors.color}</ValueRow>
        <ValueRow label={tr('Nearest')}>{pillcolors.nearest}</ValueRow>
      </CardSection>

      <CardSection title={tr('Greeting')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(greeting.tone)}>{greeting.headline}</Text>
        <ValueRow label={tr('End')}>{String(greeting.end)}</ValueRow>
        <ValueRow label={tr('Auto-leave')}>{String(greeting.leave)}</ValueRow>
        <ValueRow label={tr('Collapse')}>{String(greeting.collapse)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Wardrobe')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(wardrobe.tone)}>{wardrobe.headline}</Text>
        <ValueRow label={tr('Selection')}>{wardrobe.selection}</ValueRow>
        <ValueRow label={tr('Season')}>{wardrobe.season}</ValueRow>
        <ValueRow label={tr('Resolved')}>{wardrobe.resolved}</ValueRow>
      </CardSection>

      <CardSection title={tr('Island agents')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(islandagents.tone)}>{islandagents.headline}</Text>
        <ValueRow label={tr('Name')}>{islandagents.name}</ValueRow>
        <ValueRow label={tr('Color')}>{islandagents.color}</ValueRow>
        <ValueRow label={tr('Pill')}>{islandagents.pill}</ValueRow>
      </CardSection>

      <CardSection title={tr('Hooks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(hooks.tone)}>{hooks.headline}</Text>
        <ValueRow label={tr('View')}>{hooks.view}</ValueRow>
        <ValueRow label={tr('Step')}>{hooks.step}</ValueRow>
        <ValueRow label={tr('Settled')}>{hooks.settled ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Island FSM')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(fsm.tone)}>{fsm.headline}</Text>
        <ValueRow label={tr('State')}>{fsm.state}</ValueRow>
        <ValueRow label={tr('Entered')}>{fsm.entered}</ValueRow>
        <ValueRow label={tr('Left')}>{fsm.left}</ValueRow>
      </CardSection>

      <CardSection title={tr('Settings search')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(settingssearch.tone)}>{settingssearch.headline}</Text>
        <ValueRow label={tr('Hit')}>{settingssearch.hit}</ValueRow>
        <ValueRow label={tr('Label')}>{settingssearch.label}</ValueRow>
        <ValueRow label={tr('Line')}>{settingssearch.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Update state')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(updatestate.tone)}>{updatestate.headline}</Text>
        <ValueRow label={tr('Phase')}>{updatestate.phase}</ValueRow>
        <ValueRow label={tr('Version')}>{updatestate.version}</ValueRow>
        <ValueRow label={tr('Progress')}>{updatestate.progress}</ValueRow>
      </CardSection>

      <CardSection title={tr('Phone chat')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(phonechat.tone)}>{phonechat.headline}</Text>
        <ValueRow label={tr('Id')}>{phonechat.id}</ValueRow>
        <ValueRow label={tr('Provider')}>{phonechat.provider ?? '-'}</ValueRow>
        <ValueRow label={tr('Model')}>{phonechat.model ?? '-'}</ValueRow>
      </CardSection>

      <CardSection title={tr('State')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(state.tone)}>{state.headline}</Text>
        <ValueRow label={tr('Task')}>{state.task}</ValueRow>
        <ValueRow label={tr('Badges')}>{String(state.badges)}</ValueRow>
        <ValueRow label={tr('Line')}>{state.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Launch')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(launch.tone)}>{launch.headline}</Text>
        <ValueRow label={tr('Path')}>{launch.path}</ValueRow>
        <ValueRow label={tr('Projects')}>{String(launch.projects)}</ValueRow>
        <ValueRow label={tr('Rows')}>{String(launch.rows)}</ValueRow>
      </CardSection>

      <CardSection title={tr('File diffs')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(diff.tone)}>{diff.headline}</Text>
        <ValueRow label={tr('Path')}>{diff.path}</ValueRow>
        <ValueRow label={tr('Added')}>{String(diff.added)}</ValueRow>
        <ValueRow label={tr('Removed')}>{String(diff.removed)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Plan usage')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(plan.tone)}>{plan.headline}</Text>
        <ValueRow label={tr('Claude')}>{plan.claude}</ValueRow>
        <ValueRow label={tr('Codex')}>{plan.codex}</ValueRow>
        <ValueRow label={tr('Reset')}>{plan.reset}</ValueRow>
      </CardSection>

      <CardSection title={tr('Closed island')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(closed.tone)}>{closed.headline}</Text>
        <ValueRow label={tr('Claude')}>{closed.claude}</ValueRow>
        <ValueRow label={tr('Music')}>{closed.music}</ValueRow>
        <ValueRow label={tr('Width')}>{String(closed.width)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Animation')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(anim.tone)}>{anim.headline}</Text>
        <ValueRow label={tr('Curve')}>{anim.curve}</ValueRow>
        <ValueRow label={tr('Spring')}>{anim.spring}</ValueRow>
        <ValueRow label={tr('Line')}>{anim.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Spotify')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(spotify.tone)}>{spotify.headline}</Text>
        <ValueRow label={tr('Track')}>{spotify.track}</ValueRow>
        <ValueRow label={tr('Position')}>{spotify.position}</ValueRow>
        <ValueRow label={tr('Progress')}>{spotify.progress}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mochi desktop')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mochidesktop.tone)}>{mochidesktop.headline}</Text>
        <ValueRow label={tr('Gaze')}>{mochidesktop.gaze}</ValueRow>
        <ValueRow label={tr('Alert')}>{mochidesktop.alert ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Line')}>{mochidesktop.line}</ValueRow>
      </CardSection>

      <CardSection title={tr("What's new")}>
        <Text size="subheadline" weight="semibold" tone={toneOf(whatsnew.tone)}>{whatsnew.headline}</Text>
        <ValueRow label={tr('Version')}>{whatsnew.version}</ValueRow>
        <ValueRow label={tr('Title')}>{whatsnew.title}</ValueRow>
        <ValueRow label={tr('Items')}>{String(whatsnew.items)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Weekly recap')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(recap.tone)}>{recap.headline}</Text>
        <ValueRow label={tr('Monday')}>{recap.monday}</ValueRow>
        <ValueRow label={tr('Duration')}>{recap.duration}</ValueRow>
        <ValueRow label={tr('Range')}>{recap.range}</ValueRow>
      </CardSection>

      <CardSection title={tr('Island layout')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(islandlayout.tone)}>{islandlayout.headline}</Text>
        <ValueRow label={tr('Panel')}>{islandlayout.panel}</ValueRow>
        <ValueRow label={tr('Glow')}>{islandlayout.glow}</ValueRow>
        <ValueRow label={tr('Corner')}>{String(islandlayout.corner)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Shortcuts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(coucoushortcuts.tone)}>{coucoushortcuts.headline}</Text>
        <ValueRow label={tr('Keys')}>{coucoushortcuts.keys}</ValueRow>
        <ValueRow label={tr('Recorded')}>{coucoushortcuts.recorded}</ValueRow>
        <ValueRow label={tr('Action')}>{coucoushortcuts.action}</ValueRow>
      </CardSection>

      <CardSection title={tr('Pills')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(pills.tone)}>{pills.headline}</Text>
        <ValueRow label={tr('Main')}>{pills.main}</ValueRow>
        <ValueRow label={tr('Available')}>{String(pills.available)}</ValueRow>
        <ValueRow label={tr('Declared')}>{String(pills.declared)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mail')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(coucoumail.tone)}>{coucoumail.headline}</Text>
        <ValueRow label={tr('Name')}>{coucoumail.name}</ValueRow>
        <ValueRow label={tr('Rule')}>{coucoumail.rule}</ValueRow>
        <ValueRow label={tr('Reason')}>{coucoumail.reason}</ValueRow>
      </CardSection>

      <CardSection title={tr('WhatsApp')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(whatsapp.tone)}>{whatsapp.headline}</Text>
        <ValueRow label={tr('Preview')}>{whatsapp.preview}</ValueRow>
        <ValueRow label={tr('Ago')}>{whatsapp.ago}</ValueRow>
        <ValueRow label={tr('Line')}>{whatsapp.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Aurora background')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(aurora.tone)}>{aurora.headline}</Text>
        <ValueRow label={tr('Ground')}>{aurora.ground}</ValueRow>
        <ValueRow label={tr('Brightness')}>{aurora.brightness}</ValueRow>
        <ValueRow label={tr('Variable')}>{aurora.var}</ValueRow>
      </CardSection>

      <CardSection title={tr('GitHub')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(github.tone)}>{github.headline}</Text>
        <ValueRow label={tr('PRs')}>{github.prs}</ValueRow>
        <ValueRow label={tr('CI')}>{github.ci.value}</ValueRow>
        <ValueRow label={tr('Label')}>{github.label}</ValueRow>
      </CardSection>

      <CardSection title={tr('Notices')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(notices.tone)}>{notices.headline}</Text>
        <ValueRow label={tr('Text')}>{notices.text}</ValueRow>
        <ValueRow label={tr('Publish')}>{notices.publish ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Priority')}>{String(notices.priority)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Reply policy')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(replypolicy.tone)}>{replypolicy.headline}</Text>
        <ValueRow label={tr('Verdict')}>{replypolicy.verdict}</ValueRow>
        <ValueRow label={tr('Visible')}>{replypolicy.visible}</ValueRow>
        <ValueRow label={tr('Reason')}>{replypolicy.reason}</ValueRow>
      </CardSection>

      <CardSection title={tr('Media')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(media.tone)}>{media.headline}</Text>
        <ValueRow label={tr('Stickers')}>{media.stickers}</ValueRow>
        <ValueRow label={tr('Rating')}>{media.rating}</ValueRow>
        <ValueRow label={tr('Line')}>{media.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mail')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mail.tone)}>{mail.headline}</Text>
        <ValueRow label={tr('Choice')}>{mail.choice}</ValueRow>
        <ValueRow label={tr('Level')}>{mail.level}</ValueRow>
        <ValueRow label={tr('Cap')}>{String(mail.cap)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Tool labels')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(toollabels.tone)}>{toollabels.headline}</Text>
        <ValueRow label={tr('Key')}>{toollabels.key}</ValueRow>
        <ValueRow label={tr('App')}>{toollabels.app ?? '—'}</ValueRow>
        <ValueRow label={tr('Label')}>{toollabels.label ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Context blocks')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(contextblocks.tone)}>{contextblocks.headline}</Text>
        <ValueRow label={tr('Blocks')}>{String(contextblocks.blocks)}</ValueRow>
        <ValueRow label={tr('Turns')}>{String(contextblocks.turns)}</ValueRow>
        <ValueRow label={tr('No reply')}>{contextblocks.noReply ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Work')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(work.tone)}>{work.headline}</Text>
        <ValueRow label={tr('Calls')}>{String(work.calls)}</ValueRow>
        <ValueRow label={tr('Duration')}>{work.duration}</ValueRow>
        <ValueRow label={tr('State')}>{work.state}</ValueRow>
      </CardSection>

      <CardSection title={tr('Channel access')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(channelaccess.tone)}>{channelaccess.headline}</Text>
        <ValueRow label={tr('Summary')}>{channelaccess.summaryLine}</ValueRow>
        <ValueRow label={tr('Pairing')}>{channelaccess.pairing ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Provider')}>{channelaccess.provider}</ValueRow>
      </CardSection>

      <CardSection title={tr('Layout')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(layout.tone)}>{layout.headline}</Text>
        <ValueRow label={tr('Panes')}>{String(layout.panes)}</ValueRow>
        <ValueRow label={tr('Active')}>{layout.active}</ValueRow>
        <ValueRow label={tr('Orientation')}>{layout.orientation}</ValueRow>
      </CardSection>

      <CardSection title={tr('Draft stash')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(draftstash.tone)}>{draftstash.headline}</Text>
        <ValueRow label={tr('Entries')}>{String(draftstash.entries)}</ValueRow>
        <ValueRow label={tr('Title')}>{draftstash.title}</ValueRow>
        <ValueRow label={tr('Stamp')}>{String(draftstash.stamp)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Service')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(service.tone)}>{service.headline}</Text>
        <ValueRow label={tr('Unit')}>{service.unit}</ValueRow>
        <ValueRow label={tr('Drift')}>{service.drift ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Running')}>{service.running}</ValueRow>
      </CardSection>

      <CardSection title={tr('Plugins')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(plugins.tone)}>{plugins.headline}</Text>
        <ValueRow label={tr('Root')}>{plugins.root}</ValueRow>
        <ValueRow label={tr('API version')}>{plugins.apiVersion}</ValueRow>
        <ValueRow label={tr('Compatible')}>{plugins.compatible ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Terminal sequences')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(csiterm.tone)}>{csiterm.headline}</Text>
        <ValueRow label={tr('Prefix')}>{JSON.stringify(csiterm.prefix)}</ValueRow>
        <ValueRow label={tr('Cursor style')}>{JSON.stringify(csiterm.cursorStyle)}</ValueRow>
        <ValueRow label={tr('Scroll')}>{JSON.stringify(csiterm.scroll)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Prompt actions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(promptactions.tone)}>{promptactions.headline}</Text>
        <ValueRow label={tr('Timeout')}>{promptactions.timeout ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Surface')}>{promptactions.surface ?? '—'}</ValueRow>
        <ValueRow label={tr('In flight')}>{promptactions.inFlight ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Bot store')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(botstore.tone)}>{botstore.headline}</Text>
        <ValueRow label={tr('Valid')}>{botstore.valid ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Folder')}>{botstore.folder}</ValueRow>
        <ValueRow label={tr('Deliverable')}>{botstore.deliverable}</ValueRow>
      </CardSection>

      <CardSection title={tr('Model preferences')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(modelprefs.tone)}>{modelprefs.headline}</Text>
        <ValueRow label={tr('Default')}>{modelprefs.modelDefault}</ValueRow>
        <ValueRow label={tr('Chat')}>{modelprefs.chat ?? '—'}</ValueRow>
        <ValueRow label={tr('Levels')}>{modelprefs.levels.join(' · ')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Router')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(router.tone)}>{router.headline}</Text>
        <ValueRow label={tr('Selected')}>{router.selected.join(', ') || '—'}</ValueRow>
        <ValueRow label={tr('Everyone')}>{router.everyone ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Strategy')}>{router.strategy}</ValueRow>
      </CardSection>

      <CardSection title={tr('Command policy')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(cmdpolicy.tone)}>{cmdpolicy.headline}</Text>
        <ValueRow label={tr('Verdict')}>{cmdpolicy.verdict}</ValueRow>
        <ValueRow label={tr('Denied')}>{cmdpolicy.denied ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Read only')}>{cmdpolicy.readOnly ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Missions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(missions.tone)}>{missions.headline}</Text>
        <ValueRow label={tr('Cells')}>{missions.cells.join(' · ')}</ValueRow>
        <ValueRow label={tr('Span')}>{missions.span}</ValueRow>
        <ValueRow label={tr('Open')}>{missions.open ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('No AI')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(noai.tone)}>{noai.headline}</Text>
        <ValueRow label={tr('State')}>{noai.state}</ValueRow>
        <ValueRow label={tr('Brain')}>{noai.brain}</ValueRow>
        <ValueRow label={tr('Choices')}>{String(noai.choices)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Devices')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(devices.tone)}>{devices.headline}</Text>
        <ValueRow label={tr('All')}>{String(devices.all)}</ValueRow>
        <ValueRow label={tr('Look')}>{devices.look}</ValueRow>
        <ValueRow label={tr('Link')}>{devices.link}</ValueRow>
      </CardSection>

      <CardSection title={tr('Vault')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(vault.tone)}>{vault.headline}</Text>
        <ValueRow label={tr('Variable')}>{vault.variable}</ValueRow>
        <ValueRow label={tr('Title')}>{vault.title}</ValueRow>
        <ValueRow label={tr('Policy')}>{vault.policy}</ValueRow>
      </CardSection>

      <CardSection title={tr('Tool replay')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(toolreplay.tone)}>{toolreplay.headline}</Text>
        <ValueRow label={tr('Kept')}>{String(toolreplay.kept)}</ValueRow>
        <ValueRow label={tr('Replay')}>{toolreplay.replay ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Outcome')}>{toolreplay.outcome}</ValueRow>
      </CardSection>

      <CardSection title={tr('Secret cleanup')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(secretcleanup.tone)}>{secretcleanup.headline}</Text>
        <ValueRow label={tr('Kind')}>{secretcleanup.kind}</ValueRow>
        <ValueRow label={tr('Retry due')}>{String(secretcleanup.retryDue)}</ValueRow>
        <ValueRow label={tr('Backup due')}>{String(secretcleanup.backupDue)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Avatar')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(avatar.tone)}>{avatar.headline}</Text>
        <ValueRow label={tr('Hex')}>{avatar.hex}</ValueRow>
        <ValueRow label={tr('Eye')}>{avatar.eye}</ValueRow>
        <ValueRow label={tr('Contrast')}>{avatar.contrast}</ValueRow>
      </CardSection>

      <CardSection title={tr('Providers')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(providers.tone)}>{providers.headline}</Text>
        <ValueRow label={tr('Keys')}>{String(providers.keys)}</ValueRow>
        <ValueRow label={tr('Usable models')}>{String(providers.usable)}</ValueRow>
        <ValueRow label={tr('Guess')}>{providers.guess}</ValueRow>
      </CardSection>

      <CardSection title={tr('Coding plans')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(plans.tone)}>{plans.headline}</Text>
        <ValueRow label={tr('Provider plan')}>{plans.providerPlan ?? '—'}</ValueRow>
        <ValueRow label={tr('Choice')}>{plans.choice}</ValueRow>
        <ValueRow label={tr('Key plan')}>{plans.keyPlan ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('Accounts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(accounts.tone)}>{accounts.headline}</Text>
        <ValueRow label={tr('State')}>{accounts.state}</ValueRow>
        <ValueRow label={tr('Action')}>{accounts.action}</ValueRow>
        <ValueRow label={tr('Title')}>{accounts.title}</ValueRow>
      </CardSection>

      <CardSection title={tr('Engine')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(engine.tone)}>{engine.headline}</Text>
        <ValueRow label={tr('Engine')}>{engine.engine}</ValueRow>
        <ValueRow label={tr('State')}>{engine.state}</ValueRow>
        <ValueRow label={tr('Line')}>{engine.line}</ValueRow>
      </CardSection>

      <CardSection title={tr('Brain picker')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(brainpicker.tone)}>{brainpicker.headline}</Text>
        <ValueRow label={tr('Groups')}>{brainpicker.groups.join(', ')}</ValueRow>
        <ValueRow label={tr('Free')}>{String(brainpicker.free)}</ValueRow>
        <ValueRow label={tr('Keywords')}>{brainpicker.keywords}</ValueRow>
      </CardSection>

      <CardSection title={tr('Approval rules')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvalrules.tone)}>{approvalrules.headline}</Text>
        <ValueRow label={tr('Tool')}>{approvalrules.tool}</ValueRow>
        <ValueRow label={tr('SQL read')}>{approvalrules.sqlRead ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Rules')}>{String(approvalrules.rules)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Iteration')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(iteration.tone)}>{iteration.headline}</Text>
        <ValueRow label={tr('Ghosts')}>{String(iteration.ghosts)}</ValueRow>
        <ValueRow label={tr('Tools')}>{String(iteration.tools)}</ValueRow>
        <ValueRow label={tr('Restart')}>{iteration.restartLabel}</ValueRow>
      </CardSection>

      <CardSection title={tr('Recurrence')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(rrule.tone)}>{rrule.headline}</Text>
        <ValueRow label={tr('Cron')}>{rrule.cron ?? '—'}</ValueRow>
        <ValueRow label={tr('Weekdays')}>{rrule.weekdays.join(', ')}</ValueRow>
        <ValueRow label={tr('Timezone')}>{rrule.timezone}</ValueRow>
      </CardSection>

      <CardSection title={tr('Autofill')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(autofill.tone)}>{autofill.headline}</Text>
        <ValueRow label={tr('OTP')}>{String(autofill.otp)}</ValueRow>
        <ValueRow label={tr('Checkout')}>{String(autofill.checkout)}</ValueRow>
        <ValueRow label={tr('Best')}>{autofill.best}</ValueRow>
      </CardSection>

      <CardSection title={tr('Verification')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(verify.tone)}>{verify.headline}</Text>
        <ValueRow label={tr('Evidence')}>{verify.evidence}</ValueRow>
        <ValueRow label={tr('Paths')}>{String(verify.paths)}</ValueRow>
        <ValueRow label={tr('Action')}>{verify.nudgeLabel}</ValueRow>
      </CardSection>

      <CardSection title={tr('Window pin')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(contextpin.tone)}>{contextpin.headline}</Text>
        <ValueRow label={tr('Marker')}>{contextpin.marker}</ValueRow>
        <ValueRow label={tr('Pinned')}>{contextpin.pinned ? tr('Yes') : tr('No')}</ValueRow>
        <ValueRow label={tr('Ratio')}>{`${contextpin.ratio}%`}</ValueRow>
      </CardSection>

      <CardSection title={tr('Markdown tables')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mdtables.tone)}>{mdtables.headline}</Text>
        <ValueRow label={tr('Rows')}>{String(mdtables.rows)}</ValueRow>
        <ValueRow label={tr('Layout')}>{mdtables.layout}</ValueRow>
        <ValueRow label={tr('Aligned')}>{String(mdtables.aligned)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Context budget')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(contextselect.tone)}>{contextselect.headline}</Text>
        <ValueRow label={tr('Available')}>{String(contextselect.available)}</ValueRow>
        <ValueRow label={tr('Kept')}>{String(contextselect.kept)}</ValueRow>
        <ValueRow label={tr('Cache')}>{contextselect.cache}</ValueRow>
      </CardSection>

      <CardSection title={tr('Usage picker')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(picker.tone)}>{picker.headline}</Text>
        <Text size="footnote" tone="secondary">{picker.bar}</Text>
        <ValueRow label={tr('Used')}>{picker.used}</ValueRow>
        <ValueRow label={tr('Resets')}>{picker.resets}</ValueRow>
      </CardSection>

      <CardSection title={tr('Command palette')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(palette.tone)}>{palette.headline}</Text>
        <ValueRow label={tr('Command')}>{palette.command}</ValueRow>
        <ValueRow label={tr('Results')}>{String(palette.results)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Shortcuts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(shortcuts.tone)}>{shortcuts.headline}</Text>
        <ValueRow label={tr('Modifier')}>{shortcuts.modifier}</ValueRow>
        <ValueRow label={tr('Quote')}>{shortcuts.quote}</ValueRow>
        <ValueRow label={tr('Command menu')}>{shortcuts.commandMenu ?? '—'}</ValueRow>
      </CardSection>

      <CardSection title={tr('Eval metrics')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(evalextra.tone)}>{evalextra.headline}</Text>
        <ValueRow label={tr('Median')}>{String(evalextra.median)}</ValueRow>
        <ValueRow label={tr('Over 1k')}>{String(evalextra.over1k)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Connections extra')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(connextra.tone)}>{connextra.headline}</Text>
        <ValueRow label={tr('Channels')}>{connextra.channels.join(', ')}</ValueRow>
        <ValueRow label={tr('Selected')}>{String(connextra.selected)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Ranked search')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(searchextra.tone)}>{searchextra.headline}</Text>
        <ValueRow label={tr('Query')}>{searchextra.query}</ValueRow>
        <ValueRow label={tr('Matched')}>{String(searchextra.matched)}</ValueRow>
        <ValueRow label={tr('Sort')}>{searchextra.sort}</ValueRow>
      </CardSection>

      <CardSection title={tr('Memory context')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(memoryctx.tone)}>{memoryctx.headline}</Text>
        <Text size="footnote" tone="secondary">{memoryctx.preview}</Text>
        <ValueRow label={tr('Notes')}>{String(memoryctx.notes)}</ValueRow>
        <ValueRow label={tr('Hidden')}>{String(memoryctx.hidden)}</ValueRow>
      </CardSection>

      <CardSection title={tr('API errors')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(apierror.tone)}>{apierror.headline}</Text>
        <Text size="footnote" tone="secondary">{apierror.preview}</Text>
        <ValueRow label={tr('Class')}>{apierror.classLabel}</ValueRow>
        <ValueRow label={tr('Retryable')}>{apierror.retryable ? tr('Yes') : tr('No')}</ValueRow>
      </CardSection>

      <CardSection title={tr('History')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(history.tone)}>{history.headline}</Text>
        <Text size="footnote" tone="secondary">{history.preview}</Text>
        <ValueRow label={tr('Commentary')}>{String(history.commentary)}</ValueRow>
        <ValueRow label={tr('Withheld')}>{String(history.withheld)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Review queue')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(review.tone)}>{review.headline}</Text>
        <ValueRow label={tr('Mode')}>{review.mode}</ValueRow>
        <ValueRow label={tr('Queued')}>{String(review.queued)}</ValueRow>
        <ValueRow label={tr('Dispatchable')}>{String(review.dispatchable.length)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Blueprint')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(blueprint.tone)}>{blueprint.headline}</Text>
        <ValueRow label={tr('Cron')}>{blueprint.cron}</ValueRow>
        <ValueRow label={tr('Schedule')}>{blueprint.schedule}</ValueRow>
        <ValueRow label={tr('Command')}>{blueprint.slash}</ValueRow>
      </CardSection>

      <CardSection title={tr('Stream')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(stream.tone)}>{stream.headline}</Text>
        <ValueRow label={tr('Held')}>{String(stream.held)}</ValueRow>
        <ValueRow label={tr('Consumers')}>{String(stream.consumers)}</ValueRow>
        <ValueRow label={tr('Chunks')}>{String(stream.chunks)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Locale')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(i18n.tone)}>{i18n.headline}</Text>
        <ValueRow label={tr('Intl')}>{i18n.intl}</ValueRow>
        <ValueRow label={tr('Week starts')}>{i18n.weekLabel}</ValueRow>
        <ValueRow label={tr('Plural')}>{i18n.plural}</ValueRow>
      </CardSection>

      <CardSection title={tr('Quota')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(quota.tone)}>{quota.headline}</Text>
        <ValueRow label={tr('Status')}>{quota.status}</ValueRow>
        <ValueRow label={tr('Remaining')}>{`${quota.remaining}%`}</ValueRow>
        <ValueRow label={tr('Resets')}>{quota.resetPhrase}</ValueRow>
      </CardSection>

      <CardSection title={tr('Appearance')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(appearance.tone)}>{appearance.headline}</Text>
        <ValueRow label={tr('Appearance')}>{appearance.appearance}</ValueRow>
        <ValueRow label={tr('Accent')}>{appearance.accent}</ValueRow>
        <ValueRow label={tr('Body size')}>{String(appearance.bodySize)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Connections')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(connstate.tone)}>{connstate.headline}</Text>
        <ValueRow label={tr('State')}>{connstate.state}</ValueRow>
        <ValueRow label={tr('Connected')}>{String(connstate.connected)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Evaluation')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(evalResult.tone)}>{evalResult.headline}</Text>
        <ValueRow label={tr('Verdict')}>{evalResult.verdict}</ValueRow>
        <ValueRow label={tr('Score')}>{String(evalResult.score)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Search')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(search.tone)}>{search.headline}</Text>
        <ValueRow label={tr('Query')}>{search.query}</ValueRow>
        <ValueRow label={tr('Hits')}>{String(search.hits)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Mail & data')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(mailtext.tone)}>{mailtext.headline}</Text>
        <ValueRow label={tr('Address')}>{mailtext.address}</ValueRow>
        <ValueRow label={tr('Rows')}>{String(mailtext.rows)}</ValueRow>
        <ValueRow label={tr('Keys in text')}>{String(mailtext.keys)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Notifications')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(notify.tone)}>{notify.headline}</Text>
        <ValueRow label={tr('State')}>{notify.state}</ValueRow>
        <ValueRow label={tr('Diagnostic')}>{String(notify.diagnostic)}</ValueRow>
        <ValueRow label={tr('Failed')}>{String(notify.failed)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Markdown')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(markdown.tone)}>{markdown.headline}</Text>
        <Text size="footnote" tone="secondary">{markdown.preview}</Text>
        <ValueRow label={tr('Blocks')}>{String(markdown.blocks)}</ValueRow>
        <ValueRow label={tr('Mentions')}>{String(markdown.mentions)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Local format')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(localfmt.tone)}>{localfmt.headline}</Text>
        <ValueRow label={tr('Clock')}>{localfmt.clock}</ValueRow>
        <ValueRow label={tr('Weekday')}>{localfmt.weekday}</ValueRow>
        <ValueRow label={tr('Tokens')}>{localfmt.tokens}</ValueRow>
        <ValueRow label={tr('Budget')}>{localfmt.budget}</ValueRow>
      </CardSection>

      <CardSection title={tr('Text hygiene')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(textfmt.tone)}>{textfmt.headline}</Text>
        <ValueRow label={tr('Handle')}>{textfmt.handle}</ValueRow>
        <ValueRow label={tr('Invalid emails')}>{String(textfmt.invalidEmails)}</ValueRow>
        <ValueRow label={tr('Hidden marks')}>{String(textfmt.hidden)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Context budget')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agenteschat.windowTone)}>{agenteschat.headline}</Text>
        <ValueRow label={tr('Window')}>{agenteschat.window}</ValueRow>
        <ValueRow label={tr('Mode')}>{agenteschat.auto}</ValueRow>
      </CardSection>

      <CardSection title={tr('Run model')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(openbot.tone)}>{openbot.headline}</Text>
        <ValueRow label={tr('Effort')}>{openbot.effort}</ValueRow>
        <ValueRow label={tr('Route')}>{openbot.route}</ValueRow>
      </CardSection>

      <CardSection title={tr('Learning')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(opendots.learningTone)}>{opendots.headline}</Text>
        <ValueRow label={tr('Container')}>{opendots.container}</ValueRow>
        <ValueRow label={tr('Internal messages')}>{String(opendots.internal)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Context window')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(context.tone)}>{context.headline}</Text>
        <ValueRow label={tr('Page states')}>{context.page}</ValueRow>
        <ValueRow label={tr('Screenshots')}>{context.screenshots}</ValueRow>
        <Text size="footnote" tone="tertiary">{context.pageNote}</Text>
      </CardSection>

      <CardSection title={tr('Liveness')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(liveness.tone)}>{liveness.headline}</Text>
        <ValueRow label={tr('State')}>{liveness.state}</ValueRow>
        <ValueRow label={tr('Delivery')}>{liveness.outcome}</ValueRow>
      </CardSection>

      <CardSection title={tr('Voice dictation')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(dictation.tone)}>{dictation.headline}</Text>
        <ValueRow label={tr('Engine')}>{dictation.engine}</ValueRow>
        <ValueRow label={tr('Model')}>{dictation.model}</ValueRow>
        <ValueRow label={tr('Language')}>{dictation.language}</ValueRow>
      </CardSection>

      <CardSection title={tr('Public access')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(access.modeTone)}>{access.mode}</Text>
        <ValueRow label={tr('Routing')}>{access.routing}</ValueRow>
        {access.collections.length ? (
          <VStack gap={2}>
            {access.collections.map((item) => (
              <HStack key={item.name} gap={6}>
                <Text size="footnote" tone={item.valid ? 'text' : 'danger'}>{item.name}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Last message')}>
        <Text size="subheadline" weight="semibold">{blocks.headline}</Text>
        <Text size="footnote" tone="tertiary">{blocks.origin}</Text>
        {blocks.blocks.map((item, i) => (
          <VStack key={`${item.kind}-${i}`} gap={0}>
            <Text size="footnote" tone={toneOf(item.tone)}>{`${item.says ? '●' : '○'} ${item.text}`}</Text>
          </VStack>
        ))}
      </CardSection>

      <CardSection title={tr('Directory')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(directory.tone)}>{directory.headline}</Text>
        <Text size="footnote" tone="accent">{directory.bar}</Text>
        <ValueRow label={tr('Directory')}>{directory.directory}</ValueRow>
        <ValueRow label={tr('Integrations')}>{String(directory.integrations.length)}</ValueRow>
        {directory.integrations.map((item) => (
          <Text key={item.id} size="footnote" tone="secondary">{`${item.name} · ${item.header}`}</Text>
        ))}
      </CardSection>

      <CardSection title={tr('Prompt style')}>
        <Text size="subheadline" weight="semibold">{prompts.model}</Text>
        <Text size="footnote" tone="secondary">{prompts.price}</Text>
        <Text size="footnote" tone="tertiary">{`${prompts.context} · ${prompts.zone} · ${prompts.length}`}</Text>
        {prompts.lines.map((line, i) => (
          <Text key={i} size="footnote" tone="secondary">{line}</Text>
        ))}
      </CardSection>

      <CardSection title={tr('Latest from bdots')}>
        <Text size="subheadline" weight="semibold">{fresh.agent}</Text>
        {fresh.summary.map((row) => (
          <HStack key={row.key} gap={6}>
            <Text size="footnote" tone="tertiary">{row.key}</Text>
            <Text size="footnote" tone="secondary">{row.value}</Text>
          </HStack>
        ))}
        <Text size="footnote" tone="tertiary">{`${fresh.titles.exec} · ${fresh.titles.write}`}</Text>
      </CardSection>

      <CardSection title={tr('Agent profile')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(agent.tone)}>{agent.label}</Text>
        <Text size="footnote" tone="secondary">{agent.headline}</Text>
        {agent.lines.map((item) => (
          <HStack key={item.id} gap={6}>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{item.set ? '●' : '○'}</Text>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{`${item.label}: ${item.detail}`}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('Conversation')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(conversation.tone)}>{conversation.headline}</Text>
        <Text size="footnote" tone="secondary">{conversation.line}</Text>
        {conversation.kinds.map((kind) => (
          <HStack key={kind.kind} gap={6}>
            <Text size="footnote" tone={toneOf(kind.tone)}>{kind.label}</Text>
            <Text size="footnote" tone="accent">{kind.bar}</Text>
            <Text size="footnote" tone="secondary">{String(kind.count)}</Text>
          </HStack>
        ))}
      </CardSection>

      {failures.total !== '0' ? (
        <CardSection title={tr('Recent failures')}>
          <Text size="subheadline" weight="semibold" tone={toneOf(failures.tone)}>{failures.headline}</Text>
          {failures.categories.map((cat) => (
            <HStack key={cat.kind} gap={6}>
              <Text size="footnote" tone={toneOf(cat.tone)}>{cat.kind}</Text>
              <Text size="footnote" tone="accent">{cat.bar}</Text>
              <Text size="footnote" tone="secondary">{String(cat.count)}</Text>
            </HStack>
          ))}
          {failures.items.map((item, i) => (
            <VStack key={`${item.name}-${i}`} gap={0}>
              <Text size="footnote" tone={toneOf(item.tone)}>{item.name}</Text>
              <Text size="footnote" tone="tertiary">{`${item.reason} · ${item.age}`}</Text>
            </VStack>
          ))}
        </CardSection>
      ) : null}

      <CardSection title={tr('Approvals')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(approvals.tone)}>{approvals.headline}</Text>
        <Text size="footnote" tone="accent">{approvals.bar}</Text>
        {approvals.items.map((item) => (
          <VStack key={item.id} gap={0}>
            <Text size="footnote" tone={toneOf(item.tone)}>{item.title}</Text>
            <Text size="footnote" tone="tertiary">{`${item.detail} · ${item.age}`}</Text>
          </VStack>
        ))}
      </CardSection>

      <CardSection title={tr('Time zones')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(timezone.tone)}>{timezone.headline}</Text>
        <ValueRow label={tr('This computer')}>{timezone.local}</ValueRow>
        {timezone.all.map((zone) => (
          <HStack key={zone.name} gap={6}>
            <Text size="footnote" tone={toneOf(zone.tone)}>{zone.label}</Text>
            <Text size="footnote" tone="accent">{zone.bar}</Text>
            <Text size="footnote" tone="secondary">{String(zone.count)}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('At a glance')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(digest.tone)}>{digest.label}</Text>
        <Text size="footnote" tone="secondary">{digest.headline}</Text>
        <Text size="footnote" tone="tertiary">{digest.oneLine}</Text>
        {digest.stats.map((item) => (
          <HStack key={item.id} gap={6}>
            <Text size="footnote" tone={toneOf(item.tone)}>{item.label}</Text>
            <Text size="footnote" tone="accent">{item.value}</Text>
          </HStack>
        ))}
      </CardSection>

      {insights.description ? (
        <CardSection title={tr('About')}>
          <Text size="footnote" tone="secondary">{insights.description}</Text>
        </CardSection>
      ) : null}

      <CardSection title={tr('Model')}>
        <ValueRow label={tr('Agent')}>{insights.provider ?? tr('Unknown')}</ValueRow>
        {insights.model ? <ValueRow label={tr('Model')}>{insights.model}</ValueRow> : null}
      </CardSection>

      <CardSection title={tr('Today')}>
        <ValueRow label={tr('Tokens')}>
          {usage.limit === null ? usage.usedText : `${usage.usedText} / ${usage.limit}`}
        </ValueRow>
        <ValueRow label={tr('Skills')}>{String(skills.total)}</ValueRow>
      </CardSection>

      <CardSection title={tr('Suggestions')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(advice.tone)}>{advice.label}</Text>
        <Text size="footnote" tone="secondary">{advice.headline}</Text>
        {advice.items.map((item) => (
          <VStack key={item.id} gap={0}>
            <Text size="footnote" tone={toneOf(item.priorityTone)}>{`${item.priorityLabel}: ${item.title}`}</Text>
            <Text size="footnote" tone="tertiary">{item.detail}</Text>
          </VStack>
        ))}
      </CardSection>

      <CardSection title={tr('Session')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(session.tone)}>{session.label}</Text>
        <Text size="footnote" tone="secondary">{session.headline}</Text>
        <Text size="footnote" tone="accent">{session.bar}</Text>
        <ValueRow label={tr('Session')}>{session.session}</ValueRow>
        <ValueRow label={tr('Unread')}>{session.unread}</ValueRow>
        {session.lines.map((item) => (
          <HStack key={item.id} gap={6}>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{item.ok ? '●' : '○'}</Text>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{`${item.label}: ${item.detail}`}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('Workspace')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(workspace.tone)}>{workspace.label}</Text>
        <Text size="footnote" tone="secondary">{workspace.headline}</Text>
        <ValueRow label={tr('Folder')}>{workspace.folder}</ValueRow>
        {workspace.lines.map((item) => (
          <HStack key={item.id} gap={6}>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{item.set ? '●' : '○'}</Text>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{`${item.label}: ${item.detail}`}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('Memory')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(memory.tone)}>{memory.label}</Text>
        <Text size="footnote" tone="secondary">{memory.headline}</Text>
        <ValueRow label={tr('Shared notes')}>{memory.shared}</ValueRow>
        <Text size="footnote" tone="tertiary">{memory.sharedDetail}</Text>
        {memory.lines.map((item) => (
          <HStack key={item.id + item.title} gap={6}>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{item.on ? '●' : '○'}</Text>
            <Text size="footnote" tone={toneOf(item.stateTone)}>{`${item.title}: ${item.detail}`}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('Model tuning')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(tuning.tone)}>{tuning.effort}</Text>
        <Text size="footnote" tone="secondary">{tuning.headline}</Text>
        <ValueRow label={tr('Options')}>{tuning.count}</ValueRow>
        {tuning.enabled.length ? (
          <VStack gap={2}>
            {tuning.enabled.map((opt) => (
              <HStack key={opt.title} gap={6}>
                <Text size="footnote" tone="tertiary">{opt.title}</Text>
                <Text size="footnote" tone="accent">{opt.value}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
        {tuning.options.length ? (
          <VStack gap={2}>
            {tuning.options.map((opt) => (
              <VStack key={opt.key} gap={0}>
                <Text size="footnote" tone={toneOf(opt.tone)}>{`${opt.title}: ${opt.value}`}</Text>
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Connected accounts')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(connectors.tone)}>{connectors.headline}</Text>
        {connectors.categories.length ? (
          <VStack gap={2}>
            {connectors.categories.map((cat) => (
              <HStack key={cat.kind} gap={6}>
                <Text size="footnote" tone={toneOf(cat.tone)}>{cat.kind}</Text>
                <Text size="footnote" tone="accent">{cat.bar}</Text>
                <Text size="footnote" tone="secondary">{String(cat.count)}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
        {connectors.connectors.length ? (
          <VStack gap={2}>
            {connectors.connectors.map((item) => (
              <VStack key={item.name} gap={0}>
                <Text size="footnote" tone={toneOf(item.tone)}>{item.name}</Text>
                <Text size="footnote" tone="tertiary">{item.detail}</Text>
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Identity')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(identity.tone)}>{identity.headline}</Text>
        <ValueRow label={tr('Roster')}>{identity.band}</ValueRow>
        <ValueRow label={tr('Section')}>{identity.section}</ValueRow>
        <ValueRow label={tr('Rank')}>{String(identity.rank)}</ValueRow>
        <Text size="footnote" tone="tertiary">{`${identity.color} · ${identity.shape} · ${identity.look}`}</Text>
        {identity.traits.length ? (
          <VStack gap={2}>
            {identity.traits.map((trait) => (
              <HStack key={trait.id} gap={6}>
                <Text size="footnote" tone={toneOf(trait.stateTone)}>{trait.on ? '●' : '○'}</Text>
                <Text size="footnote" tone={toneOf(trait.stateTone)}>{`${trait.label}: ${trait.detail}`}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Resilience')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(resilience.tone)}>{resilience.label}</Text>
        <Text size="footnote" tone="accent">{resilience.bar}</Text>
        <Text size="footnote" tone="secondary">{resilience.headline}</Text>
        {resilience.switches.length ? (
          <HStack gap={8}>
            {resilience.switches.map((s) => (
              <Text key={s.label} size="footnote" tone={s.on ? 'added' : 'tertiary'}>
                {`${s.on ? '●' : '○'} ${s.label}`}
              </Text>
            ))}
          </HStack>
        ) : null}
        {resilience.fallbacks.length ? (
          <VStack gap={2}>
            {resilience.fallbacks.map((f) => (
              <VStack key={f.backend + f.model} gap={0}>
                <Text size="footnote" tone={toneOf(f.tone)}>{f.label}</Text>
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Trust')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(trust.tone)}>{trust.label}</Text>
        <Text size="footnote" tone="secondary">{trust.headline}</Text>
        <ValueRow label={tr('Approval')}>{trust.modeLabel}</ValueRow>
        <Text size="footnote" tone="tertiary">{trust.modeDetail}</Text>
        {trust.rules.length ? (
          <VStack gap={2}>
            {trust.rules.map((rule) => (
              <VStack key={`${rule.pattern}-${rule.kind}`} gap={0}>
                <Text size="footnote" tone={toneOf(rule.tone)}>{`${rule.decision}: ${rule.pattern}`}</Text>
                {rule.kind ? <Text size="footnote" tone="tertiary">{rule.kind}</Text> : null}
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Skill library')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(library.tone)}>{library.headline}</Text>
        {library.kinds.length ? (
          <VStack gap={2}>
            {library.kinds.map((kind) => (
              <HStack key={kind.kind} gap={6}>
                <Text size="footnote" tone={toneOf(kind.tone)}>{kind.kind}</Text>
                <Text size="footnote" tone="accent">{kind.bar}</Text>
                <Text size="footnote" tone="secondary">{String(kind.count)}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
        {library.skills.length ? (
          <VStack gap={2}>
            {library.skills.slice(0, 8).map((skill) => (
              <VStack key={skill.name} gap={0}>
                <Text size="footnote" tone={toneOf(skill.tone)}>{skill.name}</Text>
                <Text size="footnote" tone="tertiary">{skill.detail}</Text>
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Schedule')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(routineSummary.tone)}>{routineSummary.headline}</Text>
        <Text size="footnote" tone="accent">{routineSummary.bar}</Text>
        <ValueRow label={tr('Active')}>{String(routineSummary.active)}</ValueRow>
        <ValueRow label={tr('Paused')}>{String(routineSummary.paused)}</ValueRow>
        <ValueRow label={tr('Triggers')}>{routineSummary.mix}</ValueRow>
        {routineSummary.soonest.length ? (
          <VStack gap={2}>
            {routineSummary.soonest.map((item) => (
              <HStack key={item.id} gap={6}>
                <Text size="footnote" tone={toneOf(item.stateTone)}>{item.enabled ? '●' : '○'}</Text>
                <Text size="footnote" tone={toneOf(item.stateTone)}>{`${item.name} · ${item.trigger}`}</Text>
                {item.nextIn ? <Text size="footnote" tone="tertiary">{item.nextIn}</Text> : null}
              </HStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('This week')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(week.tone)}>{week.verdict}</Text>
        <Text size="footnote" tone="secondary">{week.headline}</Text>
        <ValueRow label={tr('Steps')}>{week.totalLabel}</ValueRow>
        <ValueRow label={tr('Trend')}>{week.trend.label}</ValueRow>
        {week.peak ? (
          <Text size="footnote" tone="secondary">{tr('Busiest')}: {week.peak.label} · {week.peak.count}</Text>
        ) : null}
        {week.top.length ? (
          <VStack gap={2}>
            {week.top.map((day) => (
              <HStack key={day.label} gap={6}>
                <Text size="footnote" tone="tertiary">{day.label}</Text>
                <Text size="footnote" tone="accent">{day.bar}</Text>
                <Text size="footnote" tone="secondary">{String(day.count)}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Capabilities')}>
        <Text size="footnote" tone="accent">{profile.bar}</Text>
        <Text size="subheadline" weight="semibold">{profile.headline}</Text>
        {profile.nextUp.length ? (
          <Text size="footnote" tone="secondary">
            {tr('Next up')}: {profile.nextUp.map((c) => c.title).join(' · ')}
          </Text>
        ) : null}
        {profile.caps.map((cap) => (
          <HStack key={cap.id} gap={6}>
            <Text size="footnote" tone={toneOf(cap.stateTone)}>{cap.enabled ? '●' : '○'}</Text>
            <Text size="footnote" tone={toneOf(cap.stateTone)}>{`${cap.title}: ${cap.detail}`}</Text>
          </HStack>
        ))}
      </CardSection>

      <CardSection title={tr('Health')}>
        <Text size="subheadline" weight="semibold" tone={toneOf(health.tone)}>{health.label}</Text>
        <Text size="footnote" tone="secondary">{health.headline}</Text>
        {health.checks.length ? (
          <VStack gap={2}>
            {health.checks.map((item) => (
              <VStack key={item.id} gap={0}>
                <Text size="footnote" tone={toneOf(item.tone)}>{`${item.title}: ${item.detail}`}</Text>
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      <CardSection title={tr('Activity')}>
        <Text size="footnote" tone="secondary">{activity.headline}</Text>
        <ValueRow label={tr('Steps')}>{String(activity.steps)}</ValueRow>
        {activity.errors ? (
          <Text size="footnote" tone="danger">
            {tr('{count} failed').replace('{count}', String(activity.errors))}
          </Text>
        ) : null}
        {activity.groups.length ? (
          <HStack gap={8}>
            {activity.groups.slice(0, 6).map((group) => (
              <Text key={group.kind} size="footnote" tone={toneOf(group.tone)}>
                {`${group.count} ${group.label}`}
              </Text>
            ))}
          </HStack>
        ) : null}
        {activity.days.length ? (
          <VStack gap={2}>
            {activity.days.slice(-5).map((day) => (
              <HStack key={day.day} gap={6}>
                <Text size="footnote" tone="tertiary">{day.label}</Text>
                <Text size="footnote" tone="accent">{'█'.repeat(Math.max(1, day.width))}</Text>
                <Text size="footnote" tone="secondary">{String(day.count)}</Text>
              </HStack>
            ))}
          </VStack>
        ) : null}
        {activity.items.length ? (
          <VStack gap={2}>
            {activity.items.slice(0, 6).map((item, i) => (
              <VStack key={`${item.text}-${i}`} gap={0}>
                <Text size="footnote" tone={toneOf(item.status === 'error' ? 'danger' : item.tone)}>{item.text}</Text>
                {item.detail ? (
                  <Text size="footnote" tone="tertiary">{item.detail}</Text>
                ) : null}
              </VStack>
            ))}
          </VStack>
        ) : null}
      </CardSection>

      {insights.recentWork.length ? (
        <CardSection title={tr('Recent work')}>
          {insights.recentWork.map((line, i) => (
            <Text key={i} size="footnote" tone="secondary">{line}</Text>
          ))}
        </CardSection>
      ) : null}

      <CardSection title={tr('Routines')}>
        {insights.routines.length === 0 ? (
          <Text size="footnote" tone="secondary">{tr('No routines yet.')}</Text>
        ) : (
          insights.routines.map((routine) => (
            <VStack key={routine.id} gap={2}>
              <HStack gap={6}>
                <Text size="subheadline" weight="semibold">{routine.name}</Text>
                {!routine.enabled ? <Text size="footnote" tone="secondary">{tr('Paused')}</Text> : null}
              </HStack>
              {routine.schedules.length ? (
                <Text size="footnote" tone="secondary">{routine.schedules.join(' · ')}</Text>
              ) : null}
              {routine.nextIn ? (
                <Text size="footnote" tone="tertiary">{tr('Next in {time}').replace('{time}', routine.nextIn)}</Text>
              ) : null}
            </VStack>
          ))
        )}
      </CardSection>
    </VStack>
  )
}
