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

    /// Gives several devices one role preset (or clears them) in one call.
    public func setTeamRoles(botId: String, assignments: [(actor: String, role: String)]) async throws {
        struct Assignment: Encodable { var actor, role: String }
        struct Body: Encodable { var botId: String; var assignments: [Assignment] }
        let rows = assignments.map { Assignment(actor: $0.actor, role: $0.role) }
        let _: Empty = try await call("setTeamRoles", Body(botId: botId, assignments: rows), timeout: 30)
    }

    /// Applies one preset to every paired device.
    public func applyTeamRolePreset(botId: String, preset: String) async throws {
        struct Body: Encodable { var botId, preset: String }
        let _: Empty = try await call("setTeamRoles", Body(botId: botId, preset: preset), timeout: 30)
    }

    /// The team's recent changes, filtered by kind, bot or who did it.
    public func teamAudit(kind: String? = nil, botId: String? = nil, by: String? = nil,
                          limit: Int? = nil) async throws -> [TeamAuditLine] {
        struct Body: Encodable { var kind, botId, by: String?; var limit: Int? }
        struct Res: Decodable { var lines: [TeamAuditLine]; var total: Int }
        let answer: Res = try await call("teamAudit", Body(kind: kind, botId: botId, by: by, limit: limit), timeout: 30)
        return answer.lines
    }

    /// The saved board views and the orders a client may send back with `sort`.
    public func teamBoardViews() async throws -> [TeamBoardView] {
        struct Res: Decodable { var views: [TeamBoardView] }
        let answer: Res = try await call("teamBoardViews", Empty(), timeout: 30)
        return answer.views
    }

    /// Saves a new view, or replaces the one whose `id` it names.
    public func saveTeamBoardView(id: String? = nil, name: String, filter: TeamBoardFilter,
                                  sort: String, descending: Bool? = nil) async throws -> TeamBoardView {
        struct Body: Encodable {
            var id: String?
            var name: String
            var filter: TeamBoardFilter
            var sort: String
            var descending: Bool?
        }
        struct Res: Decodable { var view: TeamBoardView }
        let answer: Res = try await call(
            "saveTeamBoardView",
            Body(id: id, name: name, filter: filter, sort: sort, descending: descending),
            timeout: 30,
        )
        return answer.view
    }

    public func deleteTeamBoardView(id: String) async throws {
        struct Body: Encodable { var id: String }
        let _: Empty = try await call("deleteTeamBoardView", Body(id: id), timeout: 30)
    }

    /// The board as a view, search, owner or order arranges it.
    public func teamTasks(view: String? = nil, query: String? = nil, owner: String? = nil,
                          state: String? = nil, sort: String? = nil) async throws -> [TeamTask] {
        struct Body: Encodable {
            var view, query, owner, state, sort: String?
        }
        struct Res: Decodable { var tasks: [TeamTask] }
        let answer: Res = try await call(
            "teamTasks",
            Body(view: view, query: query, owner: owner, state: state, sort: sort),
            timeout: 30,
        )
        return answer.tasks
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
    /// `across` lets the automatic choice reach the user's other computers.
    public func handoffTask(title: String, context: String, fromBotId: String? = nil, toBotId: String? = nil,
                            taskId: String? = nil, model: String? = nil, across: Bool? = nil) async throws -> TeamHandoff {
        struct Body: Encodable {
            var title, context: String
            var fromBotId, toBotId, taskId, model: String?
            var across: Bool?
        }
        struct Res: Decodable { var handoff: TeamHandoff }
        let answer: Res = try await call("handoffTask", Body(title: title, context: context, fromBotId: fromBotId,
                                                             toBotId: toBotId, taskId: taskId, model: model,
                                                             across: across), timeout: 45)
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
