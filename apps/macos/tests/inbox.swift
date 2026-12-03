import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct InboxWindowTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 85, blue: 61),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let pause = ThemeMotion.requestAnswerPause
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func aClickOnAnOptionOfTheOpenRowAnswersThatRequest() async throws {
    let bench = try await open([permission("tests", isSelected: true), finished("lint")])
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    try await click(in: bench, at: 0.2) { $0.isAnAnswer }

    #expect(bench.sent.filter(\.isAnAnswer) == [answer("tests")])
  }

  @Test func aRowThatArrivesAboveLeavesTheKeyOnItsRequestAfterAPause() async throws {
    let bench = try await open([permission("tests", isSelected: true), finished("lint")])
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    bench.model.show(
      snapshot(rows: [
        permission("deploy", isSelected: false), permission("tests", isSelected: true),
        finished("lint"),
      ]))
    press(kVK_ANSI_A, "a", in: bench)
    #expect(bench.sent.isEmpty, "a key during the pause answers nothing")

    bench.instant += Self.pause
    press(kVK_ANSI_A, "a", in: bench)

    #expect(bench.sent == [answer("tests")])
  }

  @Test func aKeyRightAfterTheSelectionMovesAnswersNothing() async throws {
    let bench = try await open([permission("tests", isSelected: true), finished("lint")])
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    bench.model.show(
      snapshot(rows: [permission("tests", isSelected: false), finished("lint", isSelected: true)]))
    bench.model.show(
      snapshot(rows: [permission("tests", isSelected: true), finished("lint")]))
    press(kVK_ANSI_D, "d", in: bench)

    #expect(bench.sent.isEmpty)
  }

  @Test func laterTakesTheRowOutAndAnswersNothing() async throws {
    let bench = try await open([permission("tests", isSelected: true), finished("lint")])
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    press(kVK_Delete, "\u{7f}", in: bench)

    #expect(bench.sent == [.putAside(subject: .request(requestIdentifier: "tests"))])
  }

  @Test func returnOnADiffOpensTheRequestPanelAndItsKeysAnswerNothingHere() async throws {
    let bench = try await open([edit("edit", isSelected: true), finished("lint")])
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    press(kVK_ANSI_A, "a", in: bench)
    press(kVK_Return, "\r", in: bench)

    #expect(bench.sent == [.chooseSelectedRow])
  }

  @Test func aClickOnTheLastRowOfALongListAnswersIt() async throws {
    let rows =
      (1...11).map { permission("request \($0)", isSelected: false) }
      + [permission("last", isSelected: true)]
    let bench = try await open(rows)
    defer { bench.panel.orderOut(nil) }
    bench.instant += Self.pause

    try await click(in: bench, at: 0.2) { $0.isAnAnswer }

    #expect(bench.sent.filter(\.isAnAnswer) == [answer("last")])
    let region = try #require(bench.region)
    #expect(region.maxY <= canvas.height)
  }

  @Test func aFinishedRowSaysHowManyFilesAreNotCommittedAndHowManyCommitsAreNew() async throws {
    let rows = [
      row(
        .session(sessionIdentifier: "changed"), isSelected: true,
        matter: .done(uncommittedFiles: 3, commits: 2)),
      finished("clean"),
    ]
    let bench = try await open(rows)
    defer { bench.panel.orderOut(nil) }

    #expect(InboxWords.heading(of: rows[0]) == "Aurora Code finished, 3 files not committed")
    #expect(InboxWords.detail(of: rows[0]) == "blossom · Fix the flaky notch tests · 2 new commits")
    #expect(InboxWords.heading(of: rows[1]) == "Aurora Code finished")
    #expect(InboxWords.detail(of: rows[1]) == "blossom · Fix the flaky notch tests")
    let region = try #require(bench.region)
    #expect(region.maxY <= canvas.height)
  }

  private func open(_ rows: [InboxRow]) async throws -> RequestBench {
    let bench = RequestBench()
    let panel = bench.panel
    bench.model.notchSize = CGSize(width: 185, height: 32)
    panel.setFrame(canvas, display: false)
    panel.onKeyPressed = { [model = bench.model] pressed in
      model.press(
        Keystroke(
          typed: pressed.typed,
          latin: pressed.latin,
          digitPosition: pressed.digitPosition,
          holdsShift: pressed.holdsShift,
          holdsAnotherModifier: pressed.holdsAnotherModifier
        )
      )
    }
    panel.onEscapePressed = { [model = bench.model] in model.stepBack() }
    panel.contentView = NSHostingView(
      rootView: ShellView(model: bench.model) { [weak bench] region in
        bench?.region = region?.frame
        panel.interact(
          within: region?.frame,
          canTakeKeys: region?.canTakeKeys ?? false,
          takesTheKeyboard: region?.takesTheKeyboard ?? false,
          hasOpenedWithoutAClick: region?.hasOpenedWithoutAClick ?? false,
          keepsTheKeysWhereItWas: region?.keepsTheKeysWhereItWas ?? false,
          showing: region?.subject
        )
      } onToastRegionChange: { _ in
      }
    )
    panel.orderBack(nil)
    bench.model.show(snapshot(rows: rows))
    try await Eventually.wait { bench.region != nil }
    let region = try #require(bench.region)
    for (takesTheKeyboard, subject) in [(true, nil), (false, NotchModel.inboxSubject)]
      as [(Bool, String?)]
    {
      panel.interact(
        within: region,
        canTakeKeys: true,
        takesTheKeyboard: takesTheKeyboard,
        hasOpenedWithoutAClick: false,
        keepsTheKeysWhereItWas: false,
        showing: subject
      )
    }
    return bench
  }

  private func click(
    in bench: RequestBench, at share: CGFloat, until isWanted: (Intent) -> Bool
  ) async throws {
    try await Eventually.click(
      in: bench.panel, within: { bench.region },
      along: { Eventually.up($0.minX + $0.width * share, of: $0) },
      until: { bench.sent.contains(where: isWanted) }
    )
  }

  private func press(_ keyCode: Int, _ characters: String, in bench: RequestBench) {
    guard
      let event = NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: [],
        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: bench.panel.windowNumber,
        context: nil, characters: characters, charactersIgnoringModifiers: characters,
        isARepeat: false, keyCode: UInt16(keyCode))
    else { return }
    bench.panel.sendEvent(event)
  }

  private func answer(_ identifier: String) -> Intent {
    .resolveRequest(requestIdentifier: identifier, optionIdentifier: "allow")
  }

  private func permission(_ identifier: String, isSelected: Bool) -> InboxRow {
    row(
      .request(requestIdentifier: identifier),
      isSelected: isSelected,
      matter: .request(
        request: pending(identifier, title: "Run the tests", content: nil),
        answersInPlace: true
      )
    )
  }

  private func edit(_ identifier: String, isSelected: Bool) -> InboxRow {
    let change = FileChange(
      fileName: "engagement.swift", isNew: false, addedCount: 1, removedCount: 1,
      lines: [.removed(text: "old"), .added(text: "new")])
    return row(
      .request(requestIdentifier: identifier),
      isSelected: isSelected,
      matter: .request(
        request: pending(
          identifier, title: "Edit engagement.swift",
          content: .changes(changes: [change], isCut: false)),
        answersInPlace: false
      )
    )
  }

  private func finished(_ identifier: String, isSelected: Bool = false) -> InboxRow {
    row(
      .session(sessionIdentifier: identifier), isSelected: isSelected,
      matter: .done(uncommittedFiles: 0, commits: 0))
  }

  private func row(_ subject: InboxSubject, isSelected: Bool, matter: InboxMatter) -> InboxRow {
    InboxRow(
      subject: subject,
      agent: Self.tile,
      project: "blossom",
      title: "Fix the flaky notch tests",
      branch: nil,
      isRun: false,
      atEpochMilliseconds: UInt64(Date().timeIntervalSince1970 * 1000),
      isSelected: isSelected,
      matter: matter
    )
  }

  private func pending(_ identifier: String, title: String, content: RequestContent?)
    -> PendingRequest
  {
    PendingRequest(
      identifier: identifier,
      agent: Self.tile,
      source: RequestSource(adapterName: "Mock", position: 1, isLookalike: false),
      description: title,
      kind: .permission(
        description: RequestDescription(
          parts: [DescriptionPart(text: title, kind: .plain)], isCut: false, hasMarks: false),
        options: [
          PermissionOption(
            identifier: "allow", name: "Allow", kind: .allowOnce, isApproval: true,
            canBeChosen: true, takesNote: false, key: AnswerKey(character: "a", holdsShift: false)),
          PermissionOption(
            identifier: "reject", name: "Reject", kind: .rejectOnce, isApproval: false,
            canBeChosen: true, takesNote: false, key: AnswerKey(character: "d", holdsShift: false)),
        ],
        content: content
      )
    )
  }

  private func snapshot(rows: [InboxRow]) -> Snapshot {
    Snapshot(
      mode: .panel(
        panel: .inbox(inbox: Inbox(rows: rows, workingCount: 2, hasOpenedByItself: false))),
      ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: .needsYou),
      cue: nil,
      tap: nil,
      preferences: Preferences(
        opensAtLogin: false,
        screen: .builtIn,
        hidesInFullScreen: false,
        countsAppsThatFillTheScreen: false,
        hidesUntilNeeded: false,
        scheme: .system,
        accent: .bloom,
        playsNeedsYouSound: false,
        playsFailedSound: false,
        playsDoneSound: false,
        playsHaptics: false,
        doneThreshold: .any,
        limitThreshold: .off,
        asksCommandLinesForLimits: false,
        commandShortcut: Shortcut(
          key: "Space",
          holdsCommand: false,
          holdsControl: false,
          holdsOption: true,
          holdsShift: false
        ),
        checksForUpdates: false,
        showsWhatRequestsWouldDo: true,
        showsWhatSessionsChanged: true,
        peekGrouping: .agent
      ),
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}

extension Intent {
  fileprivate var isAnAnswer: Bool {
    switch self {
    case .resolveRequest, .resolveRequestWithNote, .answerQuestions: true
    default: false
    }
  }
}
