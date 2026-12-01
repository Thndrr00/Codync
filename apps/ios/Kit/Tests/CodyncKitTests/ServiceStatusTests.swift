import Foundation
import Testing
@testable import CodyncKit

// Not compiled on this PC (no Xcode): the shape mirrors `servicesOverview`.

@Test func aServicesOverviewDecodesEveryService() throws {
    let data = Data(#"""
    {"services":[
      {"id":"n8n","name":"n8n","enabled":true,"state":"running","port":5678,"version":"1.90.0"},
      {"id":"opendesign","name":"OpenDesign","enabled":false,"state":"stopped","port":7456,"version":null},
      {"id":"comfyui","name":"ComfyUI","enabled":true,"state":"running","port":8188,"version":"0.3.64",
       "queue":{"available":true,"running":1,"pending":2,"items":[]}}
    ]}
    """#.utf8)
    let overview = try #require(ServicesOverview.decode(in: data))
    #expect(overview.services.count == 3)
    #expect(overview.services[0].stateLabel == "Running")
    #expect(overview.services[0].port == 5678)
    #expect(overview.services[1].stateLabel == "Stopped")
    #expect(overview.services[1].version == nil)
    #expect(overview.services[2].queue?.running == 1)
    #expect(overview.services[2].queue?.pending == 2)
}

@Test func anEmptyOrBrokenServicesAnswerIsHandled() {
    #expect(ServicesOverview.decode(in: Data(#"{"services":[]}"#.utf8))?.services.isEmpty == true)
    #expect(ServicesOverview.decode(in: Data("[]".utf8)) == nil)
    // Older hosts have no queue, and an absent one stays nil.
    let noQueue = Data(#"{"services":[{"id":"n8n","name":"n8n","enabled":true,"state":"running"}]}"#.utf8)
    #expect(ServicesOverview.decode(in: noQueue)?.services.first?.queue == nil)
}
