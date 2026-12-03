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
  var instant: TimeInterval = 0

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
      terminate: {},
      uptime: { bench?.instant ?? 0 }
    )
    bench = self
    model.notchSize = CGSize(width: 185, height: 32)
    panel.setFrame(canvas, display: false)
    panel.visibilityChanged(canBeSeen: false)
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

  var field: CGRect? {
    editor?.enclosingScrollView.map { $0.convert($0.bounds, to: nil) }
  }

  var height: CGFloat {
    region?.frame.height ?? 0
  }

  func show(_ mode: Mode, until isReady: (ReplyBench) -> Bool) async throws {
    model.show(Self.snapshot(in: .idle))
    try await Eventually.wait { region != nil }
    try await update(mode, until: isReady)
  }

  func update(_ mode: Mode, until isReady: (ReplyBench) -> Bool) async throws {
    model.show(Self.snapshot(in: mode))
    try await Eventually.wait { isReady(self) }
  }

  func showsTheReply(canReply: Bool = true) -> Bool {
    region?.subject == "reply aurora-session" && region?.takesTheKeyboard == canReply
      && (editor != nil) == canReply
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

  static func reply(
    isWorking: Bool,
    canReply: Bool = true,
    canInterrupt: Bool = true,
    queued: [String] = [],
    failure: ActingRefusal? = nil,
    failedPrompt: String? = nil,
    changes: SessionChanges? = nil,
    canJumpToTerminal: Bool = false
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
            canJumpToTerminal: canJumpToTerminal,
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
            canReply: canReply,
            changes: changes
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

@MainActor
struct ReplyingTests {
  private let reply = Intent.act(
    intent: .reply(sessionIdentifier: "aurora-session", prompt: "Run the tests"))

  @Test func returnSendsWhatWasTypedToThatSessionAndEmptiesTheField() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }

    #expect(bench.region?.takesTheKeyboard == true)
    #expect(bench.region?.subject == "reply aurora-session")
    _ = try #require(bench.editor)
    bench.type("Run the tests")
    bench.press(kVK_Return, "\r")
    #expect(bench.sent == [reply])

    try await Eventually.wait { bench.editor?.string == "" }
    #expect(bench.editor?.string == "")
  }

  @Test func typingAndSendingWithinOneTurnEmptiesTheFieldEveryTime() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }

    for attempt in 1...5 {
      bench.type("Run the tests \(attempt)")
      bench.press(kVK_Return, "\r")
      try await Eventually.wait { bench.editor?.string == "" }
      #expect(bench.editor?.string == "")
    }
    #expect(bench.sent.count == 5)
  }

  @Test func shiftReturnBreaksTheLineAndEscapeGoesBackWithoutSending() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }

    bench.type("Add")
    bench.press(kVK_Return, "\r", holding: .shift)
    bench.type("tests")
    #expect(bench.editor?.string == "Add\ntests")
    #expect(bench.sent.isEmpty)

    bench.press(kVK_Escape, "\u{1b}")
    #expect(bench.sent == [.stepBack])
  }

  @Test func aBlankReplyIsNotSentAndSaysWhy() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }

    let height = bench.height
    bench.type("   ")
    bench.press(kVK_Return, "\r")
    #expect(bench.sent.isEmpty)

    try await Eventually.wait { bench.height > height }
    #expect(bench.height > height)
    #expect(bench.editor?.string == "   ")
    #expect(bench.sent.isEmpty)
  }

  @Test func aQuickReplyOnlyFillsTheField() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false)) { $0.showsTheReply() }
    let editor = try #require(bench.editor)
    let field = try #require(bench.field)

    try await Eventually.click(
      in: bench.panel, within: { bench.region?.frame },
      along: { Eventually.up($0.minX + ThemeSpacing.panelEdge + 20, of: $0) },
      avoiding: { field },
      until: { !editor.string.isEmpty || !bench.sent.isEmpty }
    )

    #expect(editor.string == "Run the tests")
    #expect(bench.sent.isEmpty)

    bench.press(kVK_Return, "\r")
    #expect(bench.sent == [reply])
  }

  @Test func withActingOffThereIsNoFieldAndTheKeyboardIsNotTaken() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, canReply: false)) {
      $0.showsTheReply(canReply: false)
    }

    #expect(bench.editor == nil)
    #expect(bench.region?.takesTheKeyboard == false)
    bench.type("Run the tests")
    bench.press(kVK_Return, "\r")
    #expect(bench.sent.isEmpty)
  }

  @Test func aRefusalSaysSoAndGivesBackWhatTheUserTyped() async throws {
    let bench = ReplyBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(ReplyBench.reply(isWorking: false, canInterrupt: false)) {
      $0.showsTheReply()
    }

    bench.type("Run the tests")
    bench.press(kVK_Return, "\r")
    #expect(bench.sent == [reply])
    try await Eventually.wait { bench.editor?.string == "" }
    #expect(bench.editor?.string == "")
    let height = bench.height

    try await bench.update(
      ReplyBench.reply(
        isWorking: false, canInterrupt: false, failure: .held, failedPrompt: "Run the tests")
    ) { $0.editor?.string == "Run the tests" && $0.height > height }

    #expect(bench.editor?.string == "Run the tests")
    #expect(bench.height > height)
    #expect(bench.sent == [reply])
  }
}
