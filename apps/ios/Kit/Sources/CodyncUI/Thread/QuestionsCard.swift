import CodyncKit
import SwiftUI

/// A bot's questions in the chat (`ask_questions`): pick an answer for each, then send them as one
/// message. Once answered, the card shows what the user chose.
struct QuestionsCard: View {
    let entry: Entry
    @Environment(BotStore.self) private var model
    @State private var picks: [String: String] = [:]
    @State private var others: [String: String] = [:]
    @State private var sending = false
    @State private var error: String?

    private var questions: [ChatQuestion] { entry.data.questions ?? [] }
    private var answered: Bool { entry.data.status == "answered" }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Label(L10n.tr("A few questions"), systemImage: "sparkles")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(Palette.text)
            ForEach(questions) { question in
                VStack(alignment: .leading, spacing: 8) {
                    Text(question.prompt)
                        .font(.subheadline)
                        .foregroundStyle(Palette.text)
                        .fixedSize(horizontal: false, vertical: true)
                    if answered {
                        let answer = entry.data.answers?.first(where: { $0.id == question.id })?.answer
                        Text(answer ?? L10n.tr("No answer"))
                            .font(.subheadline.weight(.medium))
                            .foregroundStyle(Palette.secondary)
                    } else {
                        ForEach(question.options, id: \.self) { option in
                            choice(question, option)
                        }
                        if question.allowOther == true {
                            TextField(L10n.tr("Another answer"), text: other(question))
                                .textFieldStyle(.plain)
                                .foregroundStyle(Palette.text)
                                .padding(.horizontal, 14)
                                .padding(.vertical, 9)
                                .background(Palette.bubbleUser, in: Capsule())
                                .accessibilityLabel(L10n.tr("Another answer for \(question.prompt)"))
                        }
                    }
                }
            }
            if !answered {
                Button { send() } label: {
                    if sending {
                        HStack(spacing: 8) {
                            Spinner(size: 12)
                            Text(L10n.tr("Sending…"))
                        }
                    } else {
                        Text(L10n.tr("Send answers"))
                    }
                }
                .buttonStyle(.primary)
                .disabled(!complete || sending)
            }
            if let error {
                Text(error).font(.caption).foregroundStyle(Palette.danger)
            }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Palette.bubbleAgent, in: RoundedRectangle(cornerRadius: 18, style: .continuous))
        .padding(.trailing, 24)
    }

    /// One answer to pick; the chosen one takes the filled style.
    @ViewBuilder private func choice(_ question: ChatQuestion, _ option: String) -> some View {
        let selected = picks[question.id] == option
        let button = Button {
            picks[question.id] = option
            others[question.id] = ""
        } label: {
            Text(option)
                .font(.subheadline)
                .lineLimit(2)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityAddTraits(selected ? .isSelected : [])
        if selected {
            button.buttonStyle(.primary)
        } else {
            button.buttonStyle(.secondary)
        }
    }

    private func other(_ question: ChatQuestion) -> Binding<String> {
        Binding(
            get: { others[question.id] ?? "" },
            set: { text in
                others[question.id] = text
                if !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { picks[question.id] = nil }
            },
        )
    }

    private func answer(_ question: ChatQuestion) -> String? {
        let typed = (others[question.id] ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        return typed.isEmpty ? picks[question.id] : typed
    }

    private var complete: Bool {
        questions.allSatisfy { answer($0) != nil }
    }

    @MainActor private func send() {
        let answers = questions.compactMap { question in
            answer(question).map { QuestionsAnswer(id: question.id, answer: $0) }
        }
        guard answers.count == questions.count, !sending else { return }
        sending = true
        error = nil
        Task {
            do {
                try await model.answerQuestions(entry, answers: answers)
            } catch is CancellationError {
            } catch {
                self.error = error.localizedDescription
            }
            sending = false
        }
    }
}
