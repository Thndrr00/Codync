import Foundation

/// The remaining agentes.chat host methods. The host owns every decision; this extension only calls.
/// `AgentesValue` keeps any host answer decodable without clients guessing its shape.

public enum AgentesValue: Decodable, Sendable {
    case object([String: AgentesValue])
    case array([AgentesValue])
    case string(String)
    case number(Double)
    case bool(Bool)
    case null

    public init(from decoder: Decoder) throws {
        let box = try decoder.singleValueContainer()
        if box.decodeNil() {
            self = .null
        } else if let value = try? box.decode(Double.self) {
            self = .number(value)
        } else if let value = try? box.decode(Bool.self) {
            self = .bool(value)
        } else if let value = try? box.decode(String.self) {
            self = .string(value)
        } else if let value = try? box.decode([AgentesValue].self) {
            self = .array(value)
        } else {
            self = .object(try box.decode([String: AgentesValue].self))
        }
    }
}

public extension HostClient {
    func routinePollDue(_ body: some Encodable) async throws -> AgentesValue { try await call("routinePollDue", body) }
    func attachmentCap(_ body: some Encodable) async throws -> AgentesValue { try await call("attachmentCap", body) }
    func appendedKeys(_ body: some Encodable) async throws -> AgentesValue { try await call("appendedKeys", body) }
    func arrivesNow(_ body: some Encodable) async throws -> AgentesValue { try await call("arrivesNow", body) }
    func waitingOnYou(_ body: some Encodable) async throws -> AgentesValue { try await call("waitingOnYou", body) }
    func approvalOrder(_ body: some Encodable) async throws -> AgentesValue { try await call("approvalOrder", body) }
    func approvalMayRun(_ body: some Encodable) async throws -> AgentesValue { try await call("approvalMayRun", body) }
    func sight(_ body: some Encodable) async throws -> AgentesValue { try await call("sight", body) }
    func outageNotice(_ body: some Encodable) async throws -> AgentesValue { try await call("outageNotice", body) }
    func connectRoutine(_ body: some Encodable) async throws -> AgentesValue { try await call("connectRoutine", body) }
    func tmpPressure(_ body: some Encodable) async throws -> AgentesValue { try await call("tmpPressure", body) }
    func messageOrigin(_ body: some Encodable) async throws -> AgentesValue { try await call("messageOrigin", body) }
    func osPermissionWait(_ body: some Encodable) async throws -> AgentesValue { try await call("osPermissionWait", body) }
    func improvementApply(_ body: some Encodable) async throws -> AgentesValue { try await call("improvementApply", body) }
    func askKind(_ body: some Encodable) async throws -> AgentesValue { try await call("askKind", body) }
    func askSpeed(_ body: some Encodable) async throws -> AgentesValue { try await call("askSpeed", body) }
    func runStages(_ body: some Encodable) async throws -> AgentesValue { try await call("runStages", body) }
    func approvalsLevel(_ body: some Encodable) async throws -> AgentesValue { try await call("approvalsLevel", body) }
    func approvalAsks(_ body: some Encodable) async throws -> AgentesValue { try await call("approvalAsks", body) }
    func keepRunning(_ body: some Encodable) async throws -> AgentesValue { try await call("keepRunning", body) }
    func agentIntent(_ body: some Encodable) async throws -> AgentesValue { try await call("agentIntent", body) }
    func computerMaintenance(_ body: some Encodable) async throws -> AgentesValue { try await call("computerMaintenance", body) }
    func proposedAgent(_ body: some Encodable) async throws -> AgentesValue { try await call("proposedAgent", body) }
    func sharedSetup(_ body: some Encodable) async throws -> AgentesValue { try await call("sharedSetup", body) }
    func resourceful(_ body: some Encodable) async throws -> AgentesValue { try await call("resourceful", body) }
    func liveBlock(_ body: some Encodable) async throws -> AgentesValue { try await call("liveBlock", body) }
    func uiAction(_ body: some Encodable) async throws -> AgentesValue { try await call("uiAction", body) }
    func personalMode(_ body: some Encodable) async throws -> AgentesValue { try await call("personalMode", body) }
    func agentPass(_ body: some Encodable) async throws -> AgentesValue { try await call("agentPass", body) }
    func contextWindow(_ body: some Encodable) async throws -> AgentesValue { try await call("contextWindow", body) }
    func teamCoordinator(_ body: some Encodable) async throws -> AgentesValue { try await call("teamCoordinator", body) }
    func handoffResult(_ body: some Encodable) async throws -> AgentesValue { try await call("handoffResult", body) }
    func connectorAccount(_ body: some Encodable) async throws -> AgentesValue { try await call("connectorAccount", body) }
    func signInMethod(_ body: some Encodable) async throws -> AgentesValue { try await call("signInMethod", body) }
    func agentTombstone(_ body: some Encodable) async throws -> AgentesValue { try await call("agentTombstone", body) }
    func burstRequest(_ body: some Encodable) async throws -> AgentesValue { try await call("burstRequest", body) }
    func catchUpCheck(_ body: some Encodable) async throws -> AgentesValue { try await call("catchUpCheck", body) }
    func resumeAnchor(_ body: some Encodable) async throws -> AgentesValue { try await call("resumeAnchor", body) }
    func turnVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("turnVerdict", body) }
    func claimAdmissible(_ body: some Encodable) async throws -> AgentesValue { try await call("claimAdmissible", body) }
    func choiceCard(_ body: some Encodable) async throws -> AgentesValue { try await call("choiceCard", body) }
    func messageLink(_ body: some Encodable) async throws -> AgentesValue { try await call("messageLink", body) }
    func agentVoice(_ body: some Encodable) async throws -> AgentesValue { try await call("agentVoice", body) }
    func toolSet(_ body: some Encodable) async throws -> AgentesValue { try await call("toolSet", body) }
    func missionWorktree(_ body: some Encodable) async throws -> AgentesValue { try await call("missionWorktree", body) }
    func personFacts(_ body: some Encodable) async throws -> AgentesValue { try await call("personFacts", body) }
    func routineHandoff(_ body: some Encodable) async throws -> AgentesValue { try await call("routineHandoff", body) }
    func untrustedBlock(_ body: some Encodable) async throws -> AgentesValue { try await call("untrustedBlock", body) }
    func publicUrl(_ body: some Encodable) async throws -> AgentesValue { try await call("publicUrl", body) }
    func stuckRun(_ body: some Encodable) async throws -> AgentesValue { try await call("stuckRun", body) }
    func autonomy(_ body: some Encodable) async throws -> AgentesValue { try await call("autonomy", body) }
    func mayCall(_ body: some Encodable) async throws -> AgentesValue { try await call("mayCall", body) }
    func codeVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("codeVerdict", body) }
    func missionLimits(_ body: some Encodable) async throws -> AgentesValue { try await call("missionLimits", body) }
    func imageSize(_ body: some Encodable) async throws -> AgentesValue { try await call("imageSize", body) }
    func routinePause(_ body: some Encodable) async throws -> AgentesValue { try await call("routinePause", body) }
    func routineCatchUp(_ body: some Encodable) async throws -> AgentesValue { try await call("routineCatchUp", body) }
    func routineExhausted(_ body: some Encodable) async throws -> AgentesValue { try await call("routineExhausted", body) }
    func memoryDecay(_ body: some Encodable) async throws -> AgentesValue { try await call("memoryDecay", body) }
    func messagePreview(_ body: some Encodable) async throws -> AgentesValue { try await call("messagePreview", body) }
    func fileGate(_ body: some Encodable) async throws -> AgentesValue { try await call("fileGate", body) }
    func approvalCover(_ body: some Encodable) async throws -> AgentesValue { try await call("approvalCover", body) }
    func cronNext(_ body: some Encodable) async throws -> AgentesValue { try await call("cronNext", body) }
    func tokenVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("tokenVerdict", body) }
    func loopStopped(_ body: some Encodable) async throws -> AgentesValue { try await call("loopStopped", body) }
    func laterDelay(_ body: some Encodable) async throws -> AgentesValue { try await call("laterDelay", body) }
    func wakeVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("wakeVerdict", body) }
    func roomClear(_ body: some Encodable) async throws -> AgentesValue { try await call("roomClear", body) }
    func roomRank(_ body: some Encodable) async throws -> AgentesValue { try await call("roomRank", body) }
    func keyLineRetry(_ body: some Encodable) async throws -> AgentesValue { try await call("keyLineRetry", body) }
    func rateLimited(_ body: some Encodable) async throws -> AgentesValue { try await call("rateLimited", body) }
    func followDue(_ body: some Encodable) async throws -> AgentesValue { try await call("followDue", body) }
    func followMaySchedule(_ body: some Encodable) async throws -> AgentesValue { try await call("followMaySchedule", body) }
    func followVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("followVerdict", body) }
    func consultExpires(_ body: some Encodable) async throws -> AgentesValue { try await call("consultExpires", body) }
    func consultChainOk(_ body: some Encodable) async throws -> AgentesValue { try await call("consultChainOk", body) }
    func officeWithin(_ body: some Encodable) async throws -> AgentesValue { try await call("officeWithin", body) }
    func routineMakeWay(_ body: some Encodable) async throws -> AgentesValue { try await call("routineMakeWay", body) }
    func devicePowerRefusal(_ body: some Encodable) async throws -> AgentesValue { try await call("devicePowerRefusal", body) }
    func connectLinkCommands(_ body: some Encodable) async throws -> AgentesValue { try await call("connectLinkCommands", body) }
    func connectLinkUsable(_ body: some Encodable) async throws -> AgentesValue { try await call("connectLinkUsable", body) }
    func connectLinkState(_ body: some Encodable) async throws -> AgentesValue { try await call("connectLinkState", body) }
    func profileHolder(_ body: some Encodable) async throws -> AgentesValue { try await call("profileHolder", body) }
    func profileTake(_ body: some Encodable) async throws -> AgentesValue { try await call("profileTake", body) }
    func viewerSlotFree(_ body: some Encodable) async throws -> AgentesValue { try await call("viewerSlotFree", body) }
    func terminalSlotFree(_ body: some Encodable) async throws -> AgentesValue { try await call("terminalSlotFree", body) }
    func streamBacklog(_ body: some Encodable) async throws -> AgentesValue { try await call("streamBacklog", body) }
    func devicePollState(_ body: some Encodable) async throws -> AgentesValue { try await call("devicePollState", body) }
    func reconnectOk(_ body: some Encodable) async throws -> AgentesValue { try await call("reconnectOk", body) }
    func signInVerdict(_ body: some Encodable) async throws -> AgentesValue { try await call("signInVerdict", body) }
    func signInSpent(_ body: some Encodable) async throws -> AgentesValue { try await call("signInSpent", body) }
    func rruleNext(_ body: some Encodable) async throws -> AgentesValue { try await call("rruleNext", body) }
}
