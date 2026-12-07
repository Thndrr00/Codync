import Foundation

// MARK: - team work (host/src/teams)

extension HostClient {
    /// The live team: nodes, groups, blockers, tasks, handoffs and roles.
    public func teamOverview() async throws -> TeamOverview {
        try await call("teamOverview", Empty(), timeout: 30)
    }

    /// Gives one device a role with a bot, or `clear` restores the owner default.
    public func setTeamRole(botId: String, actor: String, role: String) async throws {
        struct Body: Encodable { var botId, actor, role: String }
        let _: Empty = try await call("setTeamRole", Body(botId: botId, actor: actor, role: role))
    }

    public func createTeamTask(title: String, detail: String = "", botId: String? = nil,
                               state: String = "todo", conversation: TeamTaskLink? = nil) async throws -> TeamTask {
        struct Body: Encodable {
            var title, detail, state: String
            var botId: String?
            var conversation: TeamTaskLink?
        }
        struct Res: Decodable { var task: TeamTask }
        let body = Body(title: title, detail: detail, state: state, botId: botId, conversation: conversation)
        let answer: Res = try await call("createTeamTask", body)
        return answer.task
    }

    public func updateTeamTask(taskId: String, patch: TeamTaskPatch) async throws -> TeamTask {
        struct Body: Encodable {
            var taskId: String
            var title, detail, botId, state, blocker, evidence, routineId: String?
        }
        struct Res: Decodable { var task: TeamTask }
        let body = Body(taskId: taskId, title: patch.title, detail: patch.detail, botId: patch.botId,
                        state: patch.state, blocker: patch.blocker, evidence: patch.evidence,
                        routineId: patch.routineId)
        let answer: Res = try await call("updateTeamTask", body)
        return answer.task
    }

    /// Hands `title` and its context to `toBotId`, or lets the host choose by health, load and model.
    public func handoffTask(title: String, context: String, fromBotId: String? = nil, toBotId: String? = nil,
                            taskId: String? = nil, model: String? = nil) async throws -> TeamHandoff {
        struct Body: Encodable {
            var title, context: String
            var fromBotId, toBotId, taskId, model: String?
        }
        struct Res: Decodable { var handoff: TeamHandoff }
        let answer: Res = try await call("handoffTask", Body(title: title, context: context, fromBotId: fromBotId,
                                                             toBotId: toBotId, taskId: taskId, model: model), timeout: 45)
        return answer.handoff
    }

    /// A control-room intervention: `pause`, `askSummary`, `reassign` or `clearBlocker`.
    public func teamAction(_ action: String, botId: String? = nil, taskId: String? = nil) async throws -> TeamOverview {
        struct Body: Encodable { var action: String; var botId, taskId: String? }
        return try await call("teamAction", Body(action: action, botId: botId, taskId: taskId), timeout: 30)
    }

    /// Closes a handoff by hand; `cancelled` moves its card back to todo, `failed` blocks it with a line.
    public func handoffClose(handoffId: String, status: String = "cancelled") async throws -> TeamOverview {
        struct Body: Encodable { var handoffId, status: String }
        return try await call("handoffClose", Body(handoffId: handoffId, status: status), timeout: 30)
    }
}
