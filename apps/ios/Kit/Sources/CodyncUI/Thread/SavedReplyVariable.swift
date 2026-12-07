import CodyncKit
import SwiftUI

/// The saved-reply variables the host fills, as the picker and the editor name them: `{{bot}}`, `{{computer}}`,
/// `{{date}}`, `{{time}}`, `{{datetime}}`. A placeholder the host doesn't know stays as typed.
enum SavedReplyVariable: String, CaseIterable, Identifiable {
    case bot, computer, date, time, datetime

    var id: String { rawValue }
    var token: String { "{{\(rawValue)}}" }

    var title: String {
        switch self {
        case .bot: "This bot's name"
        case .computer: "This computer's name"
        case .date: "Today's date"
        case .time: "The time now"
        case .datetime: "The date and time now"
        }
    }
}

/// The one line under the list that names the variables, so a person knows what they can type.
struct SavedReplyVariablesHint: View {
    var body: some View {
        Text(SavedReplyVariable.allCases.map(\.token).joined(separator: ", "))
            .font(.caption2)
            .foregroundStyle(Palette.tertiary)
            .textSelection(.enabled)
            .accessibilityLabel("Variables: \(SavedReplyVariable.allCases.map(\.title).joined(separator: ", "))")
    }
}
