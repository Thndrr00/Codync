import Foundation
import Testing
@testable import CodyncKit

struct SecurityCenterTests {
    @Test func devicesCarryKeysScopesAccessAndAlerts() throws {
        let data = Data(
            #"{"signKey":"sign","boxKey":"box","revocationNotice":"Revoking disconnects it.","activityNotice":"Recorded decisions only.","devices":[{"key":"device","name":"iPhone","platform":"ios","source":"local","scopes":["control","screen"],"createdAt":1,"lastSeenAt":2,"leaseUntil":null,"connected":true,"isCurrent":true,"canRevoke":true,"alerts":["New access"]}],"activity":[{"at":3,"action":"A device paired"}]}"#
                .utf8
        )
        let center = try JSONDecoder().decode(SecurityCenter.self, from: data)
        #expect(center.devices.first?.key == "device")
        #expect(center.devices.first?.scopes == ["control", "screen"])
        #expect(center.devices.first?.lastSeenAt == 2)
        #expect(center.devices.first?.alerts == ["New access"])
        #expect(center.activity.first?.action == "A device paired")
    }
    @Test func anEmptyCenterDoesNotInventDevices() throws {
        let data = Data(
            #"{"signKey":"sign","boxKey":"box","revocationNotice":"","activityNotice":"","devices":[],"activity":[]}"#.utf8
        )
        let center = try JSONDecoder().decode(SecurityCenter.self, from: data)
        #expect(center.devices.isEmpty)
        #expect(center.activity.isEmpty)
    }
}
