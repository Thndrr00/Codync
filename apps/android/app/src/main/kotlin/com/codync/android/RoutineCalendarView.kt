package com.codync.android

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import com.codync.android.core.Bot
import com.codync.android.core.RoutineCalendar
import com.codync.android.design.IconButton
import com.codync.android.design.Palette
import com.codync.android.design.Type
import com.codync.android.design.outlinedCard
import com.codync.android.design.semibold
import com.codync.android.design.tr
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlinx.coroutines.CancellationException

/** The next seven days of a bot's routines (`routineCalendar`), grouped by day; read-only. */
@Composable internal fun RoutineCalendarView(bot: Bot, store: AppStore) {
    var calendar by remember(bot.id) { mutableStateOf<RoutineCalendar?>(null) }
    var error by remember(bot.id) { mutableStateOf<String?>(null) }
    var loading by remember(bot.id) { mutableStateOf(true) }
    var attempt by remember(bot.id) { mutableIntStateOf(0) }

    LaunchedEffect(bot.id, attempt) {
        loading = true
        error = null
        try {
            val zone = ZoneId.systemDefault()
            val from = LocalDate.now(zone).atStartOfDay(zone).toInstant().toEpochMilli()
            calendar = store.routineCalendar(bot.id, from, from + 7 * 86_400_000L)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (failure: Exception) {
            error = failure.message ?: "Couldn't read the calendar."
        } finally {
            loading = false
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Text(tr("Next 7 days"), Modifier.weight(1f), style = Type.system(13f).semibold, color = Palette.text)
            IconButton("Refresh calendar", "arrow.clockwise") { attempt++ }
        }
        error?.let { Text(it, style = Type.caption, color = Palette.danger) }
        val entries = calendar?.entries().orEmpty()
        when {
            loading && calendar == null -> Text(
                tr("Loading calendar…"), Modifier.outlinedCard(vertical = 14.dp),
                style = Type.system(12f), color = Palette.secondary,
            )
            entries.isEmpty() -> Text(
                tr("No runs are scheduled in the next 7 days."), Modifier.outlinedCard(vertical = 14.dp),
                style = Type.system(12f), color = Palette.secondary,
            )
            else -> {
                val zone = ZoneId.systemDefault()
                val groups = entries.groupBy { Instant.ofEpochMilli(it.at).atZone(zone).toLocalDate() }.toSortedMap()
                for ((day, rows) in groups) {
                    Text(
                        RelativeTime.day(day.atStartOfDay(zone).toInstant().toEpochMilli()),
                        Modifier.padding(start = 2.dp),
                        style = Type.caption.semibold,
                        color = Palette.secondary,
                    )
                    for (entry in rows) {
                        Row(
                            Modifier.fillMaxWidth().outlinedCard(vertical = 0.dp).padding(vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                Text(entry.name, style = Type.system(13f), color = Palette.text)
                                Text(tr(entry.status), style = Type.caption, color = statusTone(entry))
                                if (entry.conflict > 1) {
                                    Text(
                                        tr("{count} routines at this time").replace("{count}", entry.conflict.toString()),
                                        style = Type.caption2,
                                        color = Palette.attention,
                                    )
                                }
                            }
                            Spacer(Modifier.width(8.dp))
                            Text(
                                Instant.ofEpochMilli(entry.at).atZone(zone).format(TIME),
                                style = Type.caption,
                                color = Palette.secondary,
                            )
                        }
                    }
                }
            }
        }
    }
}

private val TIME: DateTimeFormatter = DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT)

private fun statusTone(entry: RoutineCalendar.Entry) = when {
    entry.status == "Scheduled" -> Palette.secondary
    entry.status.contains("failed", true) || entry.status.contains("interrupted", true) -> Palette.danger
    entry.isRun -> Palette.text
    else -> Palette.secondary
}
