import AppKit
import Bridge
import Carbon.HIToolbox
import Testing

@testable import Presentation

@MainActor
struct RenamingTests {
  private static let aurora = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 85, blue: 61),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )

  @Test func theRenameKeyAsksToRenameTheSelectedRowAndOpensAFieldThatHoldsTheKeyboard()
    async throws
  {
    let window = PeekWindow(tiles: [Self.aurora])
    defer { window.close() }

    try await window.show(Self.peek(isRenaming: false))
    #expect(window.model.press(GroupingTests.keystroke("r")))
    #expect(window.sent.last == .beginRenaming)
    #expect(window.regions.last??.takesTheKeyboard == false)

    try await window.update(Self.peek(isRenaming: true), until: \.isRenaming)

    let editor = try #require(window.firstResponder as? NSTextView)
    #expect(editor.string == "Refactor the reducer")
    #expect(window.regions.last??.takesTheKeyboard == true)
    #expect(!window.model.press(GroupingTests.keystroke("g")))
  }

  @Test func returnSendsTheTypedNameAndTheArrowsMoveNothing() async throws {
    let window = PeekWindow(tiles: [Self.aurora])
    defer { window.close() }

    try await window.show(Self.peek(isRenaming: false))
    try await window.update(Self.peek(isRenaming: true), until: \.isRenaming)
    _ = try #require(window.firstResponder as? NSTextView)

    let up = try #require(UnicodeScalar(NSUpArrowFunctionKey))
    let down = try #require(UnicodeScalar(NSDownArrowFunctionKey))
    window.type("Release checks")
    window.type(String(up), keyCode: UInt16(kVK_UpArrow))
    window.type(String(down), keyCode: UInt16(kVK_DownArrow))
    window.type("\r", keyCode: UInt16(kVK_Return))
    try await Eventually.wait { !window.sent.isEmpty }

    #expect(
      window.sent == [.renameSession(sessionIdentifier: "reducer", title: "Release checks")])
  }

  @Test func escapeStepsBackWithoutSendingAName() async throws {
    let window = PeekWindow(tiles: [Self.aurora])
    defer { window.close() }

    try await window.show(Self.peek(isRenaming: false))
    try await window.update(Self.peek(isRenaming: true), until: \.isRenaming)
    _ = try #require(window.firstResponder as? NSTextView)

    window.type("Release")
    window.type("\u{1b}", keyCode: UInt16(kVK_Escape))
    try await Eventually.wait { !window.sent.isEmpty }

    #expect(window.sent == [.stepBack])
  }

  @Test func theKeyboardThatLeavesSavesWhatWasTypedAndBackIsLeftToTheField() async throws {
    let window = PeekWindow(tiles: [Self.aurora])
    defer { window.close() }

    try await window.show(Self.peek(isRenaming: true))
    window.model.typeName("Release checks")

    #expect(!window.model.goBack())
    window.model.keyboardLost()

    #expect(
      window.sent == [
        .closeCommandBar,
        .renameSession(sessionIdentifier: "reducer", title: "Release checks"),
      ])
  }

  private static func peek(isRenaming: Bool) -> Peek {
    let row = SessionRow(
      identifier: "reducer",
      title: "blossom · Refactor the reducer",
      branch: nil,
      badge: nil,
      reason: nil,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [],
      stage: nil,
      isSelected: true
    )
    return Peek(
      listing: .agents(groups: [
        PeekGroup(agent: aurora, sessionCount: 1, entries: [.session(row: row)], limits: [])
      ]),
      sessionCount: 1,
      renaming: isRenaming
        ? ShownRenaming(sessionIdentifier: "reducer", title: "Refactor the reducer") : nil,
      hasOpenedByItself: false
    )
  }
}
