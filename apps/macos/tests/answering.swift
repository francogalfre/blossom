import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
final class RequestBench {
  let panel: NotchPanel
  let model: NotchModel
  var sent: [Intent] = []
  var region: CGRect?
  var instant: TimeInterval = 0

  init() {
    let panel = NotchPanel(
      armingDwell: 0, answerPause: 0, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    self.panel = panel
    weak var bench: RequestBench?
    model = NotchModel(
      isArmed: { panel.isArmed(for: $0) },
      canAnswer: { panel.canAnswer($0) },
      canBeChosen: { panel.canBeChosen($0) },
      send: { bench?.sent.append($0) },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {},
      uptime: { bench?.instant ?? 0 }
    )
    bench = self
    panel.visibilityChanged(canBeSeen: false)
  }
}

@MainActor
struct RequestWindowTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 90, green: 90, blue: 90),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func theDiffIsDrawnInColorsAndAClickOnAllowAllows() async throws {
    let change = FileChange(
      fileName: "engagement.swift",
      isNew: false,
      addedCount: 1,
      removedCount: 1,
      lines: [
        .kept(text: "    panel.pointerEntered()"),
        .removed(text: "    try await Task.sleep(for: .milliseconds(50))"),
        .added(text: "    await model.settle()"),
        .folded(count: 12),
      ]
    )
    let bench = try await open(permission(content: .changes(changes: [change], isCut: false)))
    defer { bench.panel.orderOut(nil) }

    let added: (Pixel) -> Bool = { $0.green > 0.55 && $0.red < 0.4 }
    let removed: (Pixel) -> Bool = { $0.red > 0.75 && $0.green < 0.5 && $0.blue < 0.45 }
    try await Eventually.wait(every: Eventually.drawing) {
      guard let region = bench.region, let drawn = bitmap(of: bench.panel) else { return false }
      return hasPixel(in: region, of: drawn, matching: added)
        && hasPixel(in: region, of: drawn, matching: removed)
    }
    let region = try #require(bench.region)
    let drawn = try #require(bitmap(of: bench.panel))
    #expect(hasPixel(in: region, of: drawn, matching: added))
    #expect(hasPixel(in: region, of: drawn, matching: removed))

    try await clickTheFirstAnswer(in: bench, at: 0.2)

    #expect(
      bench.sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "allow")])
  }

  @Test func aDiffOfTwoThousandLinesStaysOnTheCanvasAndAllowStillAnswers() async throws {
    let lines = (1...2000).map { ChangedLine.added(text: "let line\($0) = \($0)") }
    let change = FileChange(
      fileName: "generated.swift", isNew: true, addedCount: 2000, removedCount: 0, lines: lines)
    let longTitle = String(repeating: "bun run build --filter everything ", count: 4)
    let bench = try await open(
      permission(content: .changes(changes: [change], isCut: true), title: longTitle))
    defer { bench.panel.orderOut(nil) }

    try await Eventually.wait { (bench.region?.height ?? 0) > ThemeSizes.requestContentLimit }
    try await clickTheFirstAnswer(in: bench, at: 0.2)

    let region = try #require(bench.region)
    #expect(region.maxY <= canvas.height)
    #expect(region.height > ThemeSizes.requestContentLimit)

    #expect(
      bench.sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "allow")])
  }

  @Test func aLongTitleOverALongDiffStillFitsTheCanvasAndRejectAnswers() async throws {
    let lines = (1...2000).map { ChangedLine.removed(text: "let line\($0) = \($0)") }
    let change = FileChange(
      fileName: "generated.swift", isNew: false, addedCount: 0, removedCount: 2000, lines: lines)
    let longTitle = String(repeating: "bun run build --filter everything ", count: 30)
    let bench = try await open(
      permission(content: .changes(changes: [change], isCut: true), title: longTitle))
    defer { bench.panel.orderOut(nil) }

    try await clickTheFirstAnswer(in: bench, at: 0.8)

    let region = try #require(bench.region)
    #expect(region.maxY <= canvas.height)

    #expect(
      bench.sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "reject")])
  }

  @Test func theCommandIsDrawnAndItsKeysStillAnswer() async throws {
    let bench = try await open(
      permission(content: .command(text: "cd apps/macos\nbun run test", isCut: false)))
    defer { bench.panel.orderOut(nil) }

    press(kVK_DownArrow, "", in: bench)
    press(kVK_ANSI_D, "d", in: bench)

    #expect(
      bench.sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "reject")])
  }

  @Test func theOptionThatTakesANoteOpensAFieldWhoseTextGoesWithReturn() async throws {
    let bench = try await open(plan())
    defer { bench.panel.orderOut(nil) }

    press(kVK_ANSI_D, "d", in: bench)
    try await Eventually.wait { bench.panel.firstResponder is NSTextView }
    #expect(bench.panel.firstResponder is NSTextView)

    type("Keep 1 2 3 4 a d", in: bench)
    press(kVK_Tab, "\t", in: bench)
    press(kVK_UpArrow, "", in: bench)
    #expect(bench.sent.isEmpty)

    press(kVK_Return, "\r", in: bench)

    #expect(
      bench.sent == [
        .resolveRequestWithNote(
          requestIdentifier: "planned", optionIdentifier: "keep", note: "Keep 1 2 3 4 a d")
      ]
    )
  }

  @Test func escLeavesTheNoteWithoutSendingAndABlankNoteIsNotSent() async throws {
    let bench = try await open(plan())
    defer { bench.panel.orderOut(nil) }

    try await clickTheFirstAnswer(in: bench, at: 0.75)
    try await Eventually.wait { bench.panel.firstResponder is NSTextView }
    #expect(bench.panel.firstResponder is NSTextView)

    press(kVK_Return, "\r", in: bench)
    type("Not yet", in: bench)
    press(kVK_Escape, "\u{1b}", in: bench)
    try await Eventually.wait { !(bench.panel.firstResponder is NSTextView) }

    #expect(bench.sent.isEmpty)
    #expect(!(bench.panel.firstResponder is NSTextView))
    let request = try #require(bench.model.shownRequest?.request)
    #expect(bench.model.draft(of: request).notedOptionIdentifier == nil)
  }

  @Test func twoQuestionsAreAnsweredOneByOneAndSentTogether() async throws {
    let bench = try await open(questions())
    defer { bench.panel.orderOut(nil) }
    let request = try #require(bench.model.shownRequest?.request)

    press(kVK_ANSI_2, "2", in: bench)
    #expect(bench.sent.isEmpty)
    press(kVK_ANSI_1, "1", in: bench)
    #expect(!bench.model.draft(of: request).isTyping)

    bench.instant += ThemeMotion.requestAnswerPause
    press(kVK_ANSI_1, "1", in: bench)
    try await Eventually.wait { bench.panel.firstResponder is NSTextView }
    #expect(bench.panel.firstResponder is NSTextView)
    type("users 1 2", in: bench)
    press(kVK_Tab, "\t", in: bench)
    #expect(bench.sent.isEmpty)
    press(kVK_Return, "\r", in: bench)

    #expect(
      bench.sent == [
        .answerQuestions(
          requestIdentifier: "asked",
          answers: [.chosen(optionIdentifier: "sqlite"), .typed(text: "users 1 2")]
        )
      ]
    )
  }

  @Test func escGoesBackAQuestionAndOnTheFirstPutsTheRequestOff() async throws {
    let bench = try await open(questions())
    defer { bench.panel.orderOut(nil) }
    let request = try #require(bench.model.shownRequest?.request)

    press(kVK_ANSI_1, "1", in: bench)
    bench.instant += ThemeMotion.requestAnswerPause
    #expect(bench.model.draft(of: request).answers.count == 1)

    press(kVK_Escape, "\u{1b}", in: bench)
    #expect(bench.model.draft(of: request).answers.isEmpty)
    #expect(bench.sent.isEmpty)

    press(kVK_Escape, "\u{1b}", in: bench)
    #expect(bench.sent == [.stepBack])
  }

  @Test func aQuestionAnsweredTwiceInARowAnswersTheNextOneOnlyAfterThePause() async throws {
    let bench = try await open(questions())
    defer { bench.panel.orderOut(nil) }
    let request = try #require(bench.model.shownRequest?.request)

    press(kVK_ANSI_1, "1", in: bench)
    press(kVK_ANSI_1, "1", in: bench)

    #expect(bench.model.draft(of: request).answers.count == 1)
    #expect(!bench.model.draft(of: request).isTyping)
  }

  private func open(_ request: PendingRequest) async throws -> RequestBench {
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
    panel.onLeftArrowPressed = { [model = bench.model] in model.goBack() }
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
    bench.model.show(snapshot(showing: request))
    try await Eventually.wait { bench.region != nil }
    let region = try #require(bench.region)
    for (takesTheKeyboard, subject) in [(true, nil), (false, request.identifier)]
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

  private func clickTheFirstAnswer(in bench: RequestBench, at share: CGFloat) async throws {
    let request = try #require(bench.model.shownRequest?.request)
    try await Eventually.click(
      in: bench.panel, within: { bench.region },
      along: { Eventually.up($0.minX + $0.width * share, of: $0) },
      until: { !bench.sent.isEmpty || bench.model.draft(of: request).notedOptionIdentifier != nil }
    )
  }

  private func type(_ text: String, in bench: RequestBench) {
    for character in text {
      press(Int(kVK_ANSI_A), String(character), in: bench)
    }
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

  private func bitmap(of panel: NSPanel) -> NSBitmapImageRep? {
    guard let view = panel.contentView,
      let bitmap = view.bitmapImageRepForCachingDisplay(in: view.bounds)
    else { return nil }
    view.cacheDisplay(in: view.bounds, to: bitmap)
    return bitmap
  }

  private func hasPixel(
    in region: CGRect, of bitmap: NSBitmapImageRep, matching isMatching: (Pixel) -> Bool
  ) -> Bool {
    let scale = CGFloat(bitmap.pixelsWide) / canvas.width
    let columns = Int(region.minX * scale)..<Int(region.maxX * scale)
    let rows = Int(region.minY * scale)..<Int(region.maxY * scale)
    return rows.contains { row in
      columns.contains { column in
        guard let color = bitmap.colorAt(x: column, y: row)?.usingColorSpace(.deviceRGB) else {
          return false
        }
        return isMatching(
          Pixel(red: color.redComponent, green: color.greenComponent, blue: color.blueComponent))
      }
    }
  }

  private struct Pixel {
    let red: CGFloat
    let green: CGFloat
    let blue: CGFloat
  }

  private func permission(content: RequestContent, title: String = "Edit engagement.swift")
    -> PendingRequest
  {
    PendingRequest(
      identifier: "permitted",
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

  private func plan() -> PendingRequest {
    let blocks = [
      PlanBlock(
        kind: .heading(level: 2, spans: [span("Refactor the reducer")]), isQuoted: false),
      PlanBlock(
        kind: .item(depth: 0, marker: .ordered(number: 1), spans: [span("Split advance")]),
        isQuoted: false),
    ]
    return PendingRequest(
      identifier: "planned",
      agent: Self.tile,
      source: RequestSource(adapterName: "Mock", position: 1, isLookalike: false),
      description: "Leave plan mode",
      kind: .permission(
        description: RequestDescription(
          parts: [DescriptionPart(text: "Leave plan mode", kind: .plain)], isCut: false,
          hasMarks: false),
        options: [
          PermissionOption(
            identifier: "approve", name: "Approve", kind: .allowOnce, isApproval: true,
            canBeChosen: true, takesNote: false, key: AnswerKey(character: "a", holdsShift: false)),
          PermissionOption(
            identifier: "keep", name: "Keep planning", kind: .rejectOnce, isApproval: false,
            canBeChosen: true, takesNote: true, key: AnswerKey(character: "d", holdsShift: false)),
        ],
        content: .plan(blocks: blocks, isCut: false)
      )
    )
  }

  private func questions() -> PendingRequest {
    PendingRequest(
      identifier: "asked",
      agent: Self.tile,
      source: RequestSource(adapterName: "Mock", position: 1, isLookalike: false),
      description: "Two things before I set up the database",
      kind: .question(questions: [
        AskedQuestion(
          text: "Which database should I use?",
          options: [
            QuestionOption(
              identifier: "postgres", name: "Postgres",
              key: AnswerKey(character: "1", holdsShift: false)),
            QuestionOption(
              identifier: "sqlite", name: "SQLite",
              key: AnswerKey(character: "2", holdsShift: false)),
          ],
          typingKey: AnswerKey(character: "3", holdsShift: false)
        ),
        AskedQuestion(
          text: "What should the first table be called?",
          options: [],
          typingKey: AnswerKey(character: "1", holdsShift: false)
        ),
      ])
    )
  }

  private func span(_ text: String) -> PlanSpan {
    PlanSpan(
      text: text, isStrong: false, isEmphasis: false, isCode: false, isStruck: false,
      isLink: false)
  }

  private func snapshot(showing request: PendingRequest) -> Snapshot {
    Snapshot(
      mode: .panel(
        panel: .request(
          request: ShownRequest(
            request: request, position: 1, count: 1, nextAgent: nil, hasOpenedByItself: false,
            returnsToTheInbox: false))),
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
