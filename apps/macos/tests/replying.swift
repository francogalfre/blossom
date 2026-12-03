import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
final class ReplyBench {
  static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 85, blue: 61),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )

  let panel: NotchPanel
  let model: NotchModel
  let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)
  var sent: [Intent] = []
  var region: InteractiveRegion?

  init() {
    let panel = NotchPanel(
      armingDwell: 0, answerPause: 0, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    self.panel = panel
    weak var bench: ReplyBench?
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
      terminate: {}
    )
    bench = self
    model.notchSize = CGSize(width: 185, height: 32)
    panel.setFrame(canvas, display: false)
    panel.onKeyPressed = { [model] pressed in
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
    panel.onEscapePressed = { [model] in model.stepBack() }
    panel.onLeftArrowPressed = { [model] in model.goBack() }
    panel.contentView = NSHostingView(
      rootView: ShellView(model: model) { [weak bench] region in
        bench?.region = region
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
  }

  var editor: NSTextView? {
    panel.firstResponder as? NSTextView
  }

  func show(_ mode: Mode) async throws {
    model.show(Self.snapshot(in: .idle))
    try await Task.sleep(for: .milliseconds(300))
    try await update(mode)
  }

  func update(_ mode: Mode) async throws {
    model.show(Self.snapshot(in: mode))
    try await Task.sleep(for: .milliseconds(900))
  }

  func type(_ text: String) {
    for character in text {
      press(kVK_ANSI_A, String(character))
    }
  }

  func press(_ keyCode: Int, _ characters: String, holding modifiers: NSEvent.ModifierFlags = []) {
    guard
      let event = NSEvent.keyEvent(
        with: .keyDown, location: .zero, modifierFlags: modifiers,
        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: panel.windowNumber,
        context: nil, characters: characters, charactersIgnoringModifiers: characters,
        isARepeat: false, keyCode: UInt16(keyCode))
    else { return }
    panel.sendEvent(event)
  }

  func click(at point: CGPoint) {
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      let event = NSEvent.mouseEvent(
        with: type, location: point, modifierFlags: [],
        timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: panel.windowNumber,
        context: nil, eventNumber: 0, clickCount: 1, pressure: 1)
      if let event {
        panel.sendEvent(event)
      }
    }
  }

  func clickDown(_ column: CGFloat, until isDone: () -> Bool) async throws {
    let frame = try #require(region?.frame)
    var depth = frame.minY + ThemeSpacing.panelTop
    while depth < frame.maxY, !isDone() {
      click(at: CGPoint(x: frame.minX + column, y: canvas.height - depth))
      try await Task.sleep(for: .milliseconds(20))
      depth += 4
    }
  }

  func clickUp(_ column: CGFloat, until isDone: () -> Bool) async throws {
    let frame = try #require(region?.frame)
    var depth = frame.maxY - ThemeSpacing.footerBottom
    while depth > frame.minY, !isDone() {
      click(at: CGPoint(x: frame.minX + column, y: canvas.height - depth))
      try await Task.sleep(for: .milliseconds(20))
      depth -= 4
    }
  }

  func settle(until isDone: () -> Bool) async throws {
    var waited = 0
    while !isDone(), waited < 30 {
      try await Task.sleep(for: .milliseconds(100))
      waited += 1
    }
  }

  var height: CGFloat {
    region?.frame.height ?? 0
  }

  static func reply(
    isWorking: Bool,
    canReply: Bool = true,
    canInterrupt: Bool = true,
    queued: [String] = [],
    failure: ActingRefusal? = nil,
    failedPrompt: String? = nil
  ) -> Mode {
    .panel(
      panel: .reply(
        reply: ShownReply(
          detail: SessionDetail(
            agent: tile,
            row: SessionRow(
              identifier: "aurora-session",
              title: "Refactor the reducer",
              branch: "main",
              badge: isWorking ? nil : .done,
              reason: nil,
              sinceEpochMilliseconds: 0,
              progress: nil,
              subagents: nil,
              stages: [],
              stage: nil,
              isSelected: false
            ),
            canBeDismissed: !isWorking,
            webAddress: nil,
            canJumpToTerminal: false,
            context: [],
            steps: isWorking
              ? [
                Step(
                  content: "Read the reducer", status: .completed, beganAtEpochMilliseconds: 0,
                  endedAtEpochMilliseconds: 4_000),
                Step(
                  content: "Run the tests", status: .working, beganAtEpochMilliseconds: 4_000,
                  endedAtEpochMilliseconds: nil),
              ] : [],
            output: [],
            limits: [],
            canReply: canReply
          ),
          isWorking: isWorking,
          workedSeconds: isWorking ? nil : 720,
          canReply: canReply,
          canInterrupt: canInterrupt,
          queued: queued,
          hasRoomInTheQueue: queued.count < 8,
          failure: failure,
          failedPrompt: failedPrompt
        )
      )
    )
  }

  static func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [tile], overflowCount: 0, badge: nil),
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

@MainActor
struct ReplyingTests {
  @Test func returnSendsWhatWasTypedToThatSessionAndEmptiesTheField() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false))

    #expect(bench.region?.takesTheKeyboard == true)
    #expect(bench.region?.subject == "reply aurora-session")
    _ = try #require(bench.editor)
    bench.type("Add tests")
    bench.press(kVK_Return, "\r")
    try await bench.settle { bench.editor?.string == "" }

    #expect(
      bench.sent == [
        .act(intent: .reply(sessionIdentifier: "aurora-session", prompt: "Add tests"))
      ])
    #expect(bench.editor?.string == "")
  }

  @Test func shiftReturnBreaksTheLineAndEscapeGoesBackWithoutSending() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false))

    bench.type("Add")
    bench.press(kVK_Return, "\r", holding: .shift)
    bench.type("tests")
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.editor?.string == "Add\ntests")
    #expect(bench.sent.isEmpty)

    bench.press(kVK_Escape, "\u{1b}")
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.sent == [.stepBack])
  }

  @Test func aBlankReplyIsNotSentAndSaysWhy() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false))

    let height = bench.height
    bench.type("   ")
    bench.press(kVK_Return, "\r")
    try await Task.sleep(for: .milliseconds(900))

    #expect(bench.sent.isEmpty)
    #expect(bench.editor?.string == "   ")
    #expect(bench.height > height)
  }

  @Test func aQuickReplyOnlyFillsTheField() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false))
    let editor = try #require(bench.editor)

    try await bench.clickUp(ThemeSpacing.panelEdge + 20) {
      !editor.string.isEmpty || !bench.sent.isEmpty
    }

    #expect(editor.string == "Run the tests")
    #expect(bench.sent.isEmpty)

    bench.press(kVK_Return, "\r")
    try await Task.sleep(for: .milliseconds(100))
    #expect(
      bench.sent == [
        .act(intent: .reply(sessionIdentifier: "aurora-session", prompt: "Run the tests"))
      ])
  }

  @Test func withActingOffThereIsNoFieldAndTheKeyboardIsNotTaken() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, canReply: false))

    #expect(bench.editor == nil)
    #expect(bench.region?.takesTheKeyboard == false)
    bench.type("Add tests")
    bench.press(kVK_Return, "\r")
    try await Task.sleep(for: .milliseconds(100))
    #expect(bench.sent.isEmpty)
  }

  @Test func aRefusalSaysSoAndGivesBackWhatTheUserTyped() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, canInterrupt: false))

    bench.type("Run the tests")
    bench.press(kVK_Return, "\r")
    try await bench.settle { bench.editor?.string == "" }
    #expect(bench.editor?.string == "")
    let height = bench.height

    try await bench.update(
      ReplyBench.reply(
        isWorking: false, canInterrupt: false, failure: .held, failedPrompt: "Run the tests"))

    #expect(bench.editor?.string == "Run the tests")
    #expect(bench.height > height)
    #expect(
      bench.sent == [
        .act(intent: .reply(sessionIdentifier: "aurora-session", prompt: "Run the tests"))
      ])
  }
}
