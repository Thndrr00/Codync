import Foundation
import Testing
@testable import CodyncKit

struct SubscriptionTests {
    @Test func theFreeDefaultKeepsWorkingWithNoHostedAllowance() throws {
        let data = Data(
            #"{"plan":"local","status":"localOnly","provider":{"name":"local","label":"This computer","available":false,"notice":"No provider."},"hostedComputer":null,"limits":{"hostedComputers":0,"vcpus":0,"memoryGb":0,"diskGb":0,"cpuHoursPerMonth":0,"storageGb":0,"backupDays":0,"graceDays":0,"keepStoppedDays":0},"usage":null,"periodEnd":null,"graceEndsAt":null,"keepStoppedUntil":null,"plansUrl":null,"manageUrl":null,"actions":{"canRetry":false,"canPrepareMigration":true,"canChoosePlan":false,"canManageBilling":false},"migration":{"state":"none","exportedAt":null,"bundleBytes":0,"bots":0,"routines":0,"memoryNotes":0,"artifacts":0},"notice":"This computer works on its own.","nextStep":"Nothing to set up.","activity":[],"localNotice":"This computer keeps working.","billingNotice":"The app is free.","limitsNotice":"No hosted allowance.","warning":null}"#
                .utf8
        )
        let status = try JSONDecoder().decode(SubscriptionStatus.self, from: data)
        #expect(status.plan == "local")
        #expect(status.status == "localOnly")
        #expect(status.provider.name == "local")
        #expect(!status.provider.available)
        #expect(status.actions.canPrepareMigration)
        #expect(subscriptionRows(status).isEmpty)
    }

    @Test func aManagedPlanKeepsItsMachineLimitsUsageAndMigration() throws {
        let data = Data(
            #"{"plan":"managed","status":"active","provider":{"name":"fake","label":"fake","available":true,"notice":"Ready."},"hostedComputer":{"id":"m1","name":"Desk","state":"running","provider":"fake","address":"10.0.0.4","region":null,"createdAt":1},"limits":{"hostedComputers":1,"vcpus":2,"memoryGb":4,"diskGb":40,"cpuHoursPerMonth":10,"storageGb":8,"backupDays":7,"graceDays":14,"keepStoppedDays":30},"usage":{"cpuHours":12.5,"storageGb":6,"hostedComputers":1,"periodStart":1,"periodEnd":2},"periodEnd":9999999999999,"graceEndsAt":null,"keepStoppedUntil":null,"plansUrl":"https://codync.dev/cloud","manageUrl":null,"actions":{"canRetry":false,"canPrepareMigration":false,"canChoosePlan":true,"canManageBilling":false},"migration":{"state":"ready","exportedAt":3,"bundleBytes":100,"bots":2,"routines":1,"memoryNotes":3,"artifacts":0},"notice":"Your Codync Cloud computer is ready.","nextStep":"Pair your phone.","activity":[{"at":4,"action":"The cloud computer is ready"}],"localNotice":"This computer keeps working.","billingNotice":"Billing.","limitsNotice":"Limits.","warning":null}"#
                .utf8
        )
        let status = try JSONDecoder().decode(SubscriptionStatus.self, from: data)
        #expect(status.hostedComputer?.id == "m1")
        #expect(status.limits.vcpus == 2)
        #expect(status.usage?.cpuHours == 12.5)
        #expect(status.migration.bots == 2)
        #expect(status.migration.state == "ready")
        #expect(status.activity.first?.action == "The cloud computer is ready")
        #expect(status.plansUrl == "https://codync.dev/cloud")
        let rows = subscriptionRows(status)
        #expect(rows.map(\.label) == ["Hosted computers", "CPU this month", "Storage", "Included computer", "Daily backups"])
        #expect(rows[0].value == "1 \(L10n.tr("of")) 1")
        #expect(rows[1].value == "12.5 \(L10n.tr("of")) 10 \(L10n.tr("hours"))")
        #expect(rows[1].over)
        #expect(rows[3].value == "2 vCPU · 4 GB RAM · 40 GB \(L10n.tr("disk"))")
    }

    @Test func zeroLimitsAreLeftOutRatherThanReadingAsZeroOfZero() throws {
        let limits = SubscriptionStatus.Limits(
            hostedComputers: 0, vcpus: 0, memoryGb: 0, diskGb: 0, cpuHoursPerMonth: 0,
            storageGb: 0, backupDays: 0, graceDays: 14, keepStoppedDays: 30)
        let status = SubscriptionStatus(
            plan: "managed", status: "failed",
            provider: .init(name: "fake", label: "fake", available: true, notice: "Ready."),
            hostedComputer: nil, limits: limits, usage: nil, periodEnd: nil, graceEndsAt: nil,
            keepStoppedUntil: nil, plansUrl: nil, manageUrl: nil,
            actions: .init(canRetry: true, canPrepareMigration: false, canChoosePlan: false, canManageBilling: false),
            migration: .init(state: "none", exportedAt: nil, bundleBytes: 0, bots: 0, routines: 0, memoryNotes: 0, artifacts: 0),
            notice: "Couldn't set up.", nextStep: "Try again.", activity: [],
            localNotice: "Works.", billingNotice: "Billing.", limitsNotice: "Limits.", warning: nil)
        #expect(subscriptionRows(status).isEmpty)
        #expect(status.actions.canRetry)
    }
}
