import CodyncKit

/// An argument being typed after a `/` command (`/fast o`): the command it belongs to and the values the host offers.
struct SlashArgumentPick {
    let command: HostSlashCommand
    /// What follows the space, as typed.
    let partial: String
    /// The values that hold `partial`, once each.
    let values: [String]
}

enum SlashArguments {
    /// The argument completion for `draft`, from the host's catalog: nothing while the draft is still the bare command
    /// or a command names no values.
    static func of(_ catalog: [HostSlashCommand], draft: String) -> SlashArgumentPick? {
        let parts = draft.split(separator: " ", maxSplits: 1, omittingEmptySubsequences: false)
        guard parts.count == 2, parts[0].hasPrefix("/") else { return nil }
        let name = parts[0].dropFirst()
        guard let command = catalog.first(where: { $0.name == name }) else { return nil }
        let partial = String(parts[1])
        guard !partial.contains(where: \.isWhitespace) else { return nil }
        let needle = partial.lowercased()
        var seen = Set<String>()
        let values = command.args.flatMap(\.values).filter { value in
            (needle.isEmpty || value.lowercased().contains(needle)) && seen.insert(value).inserted
        }
        return values.isEmpty ? nil : SlashArgumentPick(command: command, partial: partial, values: values)
    }

    /// `draft` with `value` in place of the argument being typed, and a space after it.
    static func completed(_ draft: String, argument: SlashArgumentPick, value: String) -> String {
        let head = draft.dropLast(argument.partial.count)
        return "\(head)\(value) "
    }
}
