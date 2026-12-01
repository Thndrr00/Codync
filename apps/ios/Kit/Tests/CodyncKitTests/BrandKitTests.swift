import Foundation
import Testing
@testable import CodyncKit

// Not compiled on this PC (no Xcode): the shape mirrors the host's `brandKits` answer.

@Test func brandKitsCarryTheirSwatchFollowersFontsLogosAndRules() throws {
    let answer = Data(#"""
    {"kits":[{"id":"kit-acme-1a2b","name":"Acme","description":"The site and the deck",
      "sourceUrl":"https://acme.example","base":"neutral","systemId":"kit-acme-1a2b",
      "swatch":{"background":"#ffffff","surface":"#f4f4f4","text":"#141414","accent":"#ff4d00"},
      "rules":["Use the accent for actions only."],
      "logos":[{"kind":"icon","url":"https://acme.example/favicon.ico"}],
      "fonts":[{"family":"Inter","role":"heading","available":true,"fallback":"Inter"}],
      "bots":[{"id":"b1","name":"Mika","kind":"bot"}],"createdAt":1,"updatedAt":2}]}
    """#.utf8)
    let kits = BrandKit.list(in: answer)
    let kit = try #require(kits.first)
    #expect(kit.name == "Acme")
    #expect(kit.swatch.accent == "#ff4d00")
    #expect(kit.logos.first?.kindLabel == "Icon")
    #expect(kit.fonts.first?.detail == "heading · installed")
    #expect(kit.botsLine == "Mika")
    #expect(kit.logosLine == "1 logo")
    #expect(kit.fontsLine == "Inter (heading)")
    #expect(kit.rules == ["Use the accent for actions only."])
}

@Test func aBareKitKeepsTheDefaultsAnOlderHostOmits() throws {
    let kit = try #require(BrandKit.list(in: Data(#"{"kits":[{"id":"kit-bare"}]}"#.utf8)).first)
    #expect(kit.name == "kit-bare")
    #expect(kit.base == "neutral")
    #expect(kit.systemId == "kit-bare")
    #expect(kit.botsLine == "No bot follows it yet")
    #expect(kit.logosLine == "0 logos")
    #expect(kit.fontsLine == "No font listed")
    #expect(kit.rules.isEmpty)
}

@Test func aKitWithoutAnIdOrANonListAnswerIsLeftOut() {
    #expect(BrandKit.list(in: Data(#"{"kits":[{"name":"No id"}]}"#.utf8)).isEmpty)
    #expect(BrandKit.list(in: Data("[]".utf8)).isEmpty)
    #expect(BrandKit.list(in: Data("not json".utf8)).isEmpty)
}

@Test func aMissingFontSaysWhatToUseInstead() {
    let font = BrandKitFont(family: "Iowan Old Style", role: "heading", available: false, fallback: "Georgia, serif")
    #expect(font.detail == "heading · not installed; use Georgia, serif")
    let older = BrandKitFont(family: "Inter", role: "body")
    #expect(older.detail == "body")
}
