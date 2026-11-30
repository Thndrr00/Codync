import CodyncKit
import SwiftUI

/// The next seven days of a bot's routines (`routineCalendar`): clock occurrences and the runs that
/// stood for them, grouped by day. Read-only; a row does not start or edit a run.
struct RoutineCalendarView: View {
    let botId: String
    @Environment(BotStore.self) private var model
    @State private var calendar: RoutineCalendar?
    @State private var error: String?
    @State private var loading = true

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                Text(L10n.tr("Next 7 days"))
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundStyle(Palette.text)
                Spacer(minLength: 0)
                IconButton("Refresh calendar", systemImage: "arrow.clockwise") { Task { await load() } }
            }
            if let error {
                Text(error).font(.caption).foregroundStyle(Palette.danger).textSelection(.enabled)
            }
            if loading && calendar == nil {
                Text(L10n.tr("Loading calendar…"))
                    .font(.system(size: 12)).foregroundStyle(Palette.secondary)
                    .outlinedCard(vertical: 14)
            } else if entries.isEmpty {
                Text(L10n.tr("No runs are scheduled in the next 7 days."))
                    .font(.system(size: 12)).foregroundStyle(Palette.secondary)
                    .outlinedCard(vertical: 14)
            } else {
                ForEach(groups) { group in
                    VStack(alignment: .leading, spacing: 8) {
                        Text(group.day.formatted(date: .complete, time: .omitted))
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(Palette.secondary)
                            .padding(.leading, 2)
                        ForEach(group.entries) { entry in
                            HStack(spacing: 12) {
                                VStack(alignment: .leading, spacing: 3) {
                                    Text(entry.name).foregroundStyle(Palette.text)
                                    Text(L10n.tr(entry.status))
                                        .font(.caption)
                                        .foregroundStyle(statusTone(entry))
                                    if entry.conflict > 1 {
                                        Text(L10n.tr("{count} routines at this time")
                                            .replacingOccurrences(of: "{count}", with: String(entry.conflict)))
                                            .font(.caption2)
                                            .foregroundStyle(Palette.attention)
                                    }
                                }
                                Spacer(minLength: 8)
                                Text(Date(milliseconds: entry.at).formatted(date: .omitted, time: .shortened))
                                    .font(.caption.monospacedDigit())
                                    .foregroundStyle(Palette.secondary)
                            }
                            .padding(.vertical, 10)
                            .outlinedCard(vertical: 0)
                        }
                    }
                }
            }
        }
        .task(id: botId) { await load() }
    }

    private var entries: [RoutineCalendar.Entry] { calendar?.entries() ?? [] }

    private var groups: [DayGroup] {
        let byDay = Dictionary(grouping: entries) {
            Calendar.current.startOfDay(for: Date(milliseconds: $0.at))
        }
        return byDay.keys.sorted().map { day in
            DayGroup(day: day, entries: byDay[day]?.sorted { $0.at < $1.at } ?? [])
        }
    }

    private func statusTone(_ entry: RoutineCalendar.Entry) -> Color {
        if entry.status == "Scheduled" { return Palette.secondary }
        if entry.status.localizedCaseInsensitiveContains("failed")
            || entry.status.localizedCaseInsensitiveContains("interrupted") {
            return Palette.danger
        }
        return entry.isRun ? Palette.text : Palette.secondary
    }

    private func load() async {
        guard let client = model.client else { return }
        loading = true
        let now = Date.now
        let from = Calendar.current.startOfDay(for: now)
        let to = Calendar.current.date(byAdding: .day, value: 7, to: from) ?? now.addingTimeInterval(604_800)
        do {
            calendar = try await client.routineCalendar(
                botId: botId,
                from: Int64(from.timeIntervalSince1970 * 1000),
                to: Int64(to.timeIntervalSince1970 * 1000)
            )
            error = nil
        } catch is CancellationError {
        } catch {
            self.error = error.localizedDescription
        }
        loading = false
    }
}

private struct DayGroup: Identifiable {
    let day: Date
    let entries: [RoutineCalendar.Entry]
    var id: Date { day }
}
