import Foundation

/// A question a bot posted as a card in its chat (`ask_questions`): a prompt and the answers to
/// pick from, with the user's own answer allowed when the bot asked for it.
public struct ChatQuestion: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var prompt: String
    public var options: [String]
    public var allowOther: Bool?

    public init(id: String, prompt: String, options: [String], allowOther: Bool? = nil) {
        self.id = id
        self.prompt = prompt
        self.options = options
        self.allowOther = allowOther
    }
}

/// One answer to a questions card, sent back with `answerQuestions`.
public struct QuestionsAnswer: Codable, Hashable, Sendable {
    public var id: String
    public var answer: String

    public init(id: String, answer: String) {
        self.id = id
        self.answer = answer
    }
}

/// An answer the computer recorded on the card (`EntryData.answers`).
public struct AnsweredQuestion: Codable, Hashable, Sendable {
    public var id: String
    public var answer: String
}
