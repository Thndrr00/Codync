import Foundation
import Testing
@testable import CodyncKit

@Test func memoryToolsPreserveHashesAndEditableArguments() throws {
    let data = Data(#"{"id":"save","label":"Edit","args":{"base":"sha256","shared":"false"},"confirmation":"","fields":[{"key":"content","label":"Note","value":"Current note","multiline":true,"options":[]}]}"#.utf8)
    let action = try JSONDecoder().decode(MemoryWorkbenchAction.self, from: data)
    #expect(action.initialArguments == ["base": "sha256", "shared": "false", "content": "Current note"])
    #expect(action.fields[0].multiline)
}
