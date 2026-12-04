import Testing
@testable import CodyncKit

@Test func thinkingStepsReadWithoutMarkdownMarksAndKeepTheirLines() {
    #expect(ThinkingText.text("**Checking files**\n- `src/app.ts`\n- the build") == "Checking files\nsrc/app.ts\nthe build")
    #expect(ThinkingText.text("1. Read the log\n2. Retry") == "Read the log\nRetry")
    #expect(ThinkingText.text("> quoted\n### Heading") == "quoted\nHeading")
    #expect(ThinkingText.text("2 * 3 = 6, snake_case stays") == "2 * 3 = 6, snake_case stays")
}

@Test func aThoughtWithOnlyACommentIsNotAStepAndTheRawTextStaysForTheTraceTitle() {
    #expect(ThinkingText.text("<!-- internal note -->").isEmpty)
    #expect(ThinkingText.text("  \n\t").isEmpty)
    #expect(ThinkingText.text("Reads the file\n\n<!-- more? -->\nThen edits") == "Reads the file\n\nThen edits")
    #expect(ThinkingText.text("Reads\n<!-- one\ntwo -->\nThen edits") == "Reads\nThen edits")
}
