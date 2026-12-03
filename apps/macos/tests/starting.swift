import AppKit
import Bridge
import Carbon.HIToolbox
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
final class RecordingChooser: FolderChooser {
  var asked: [@MainActor (String?) -> Void] = []

  func chooseFolder(_ chosen: @escaping @MainActor (String?) -> Void) {
    asked.append(chosen)
  }
}

@MainActor
final class NewSessionBench {
  static let borealis = Tile(
    identifier: "borealis",
    displayName: "Borealis",
    initials: "BO",
    background: TileColor(red: 242, green: 242, blue: 240),
    foreground: TileColor(red: 14, green: 14, blue: 16),
    logo: nil
  )
  static let blossom = "/Users/you/blossom"

  let panel: NotchPanel
  let model: NotchModel
  let chooser = RecordingChooser()
  let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)
  let answerPause: TimeInterval
  var sent: [Intent] = []
  var region: InteractiveRegion?

  init(answerPause: TimeInterval = 0) {
    self.answerPause = answerPause
    let panel = NotchPanel(
      armingDwell: 0, answerPause: answerPause, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    self.panel = panel
    weak var bench: NewSessionBench?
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
    model.folderChooser = chooser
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
    panel.onKeyboardLost = { [model] in model.keyboardLost() }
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

  var starts: [Intent] {
    sent.filter {
      if case .act(intent: .start) = $0 { return true }
      return false
    }
  }

  func show(_ form: ShownNewSession) async throws {
    model.show(ReplyBench.snapshot(in: .idle))
    try await Eventually.wait(every: Eventually.drawing) {
      self.region != nil && self.region?.subject == nil
    }
    model.show(ReplyBench.snapshot(in: .panel(panel: .newSession(form: form))))
    try await Eventually.wait(every: Eventually.drawing) {
      self.region?.subject == NotchModel.newSessionSubject && self.editor != nil
        && self.panel.canAnswer(NotchModel.newSessionSubject) == (self.answerPause == 0)
    }
  }

  func update(_ form: ShownNewSession) {
    model.show(ReplyBench.snapshot(in: .panel(panel: .newSession(form: form))))
  }

  @discardableResult
  func until(_ isDone: () -> Bool) async throws -> Bool {
    try await Eventually.wait(until: isDone)
    return isDone()
  }

  @discardableResult
  func untilDrawn(_ isDone: () -> Bool) async throws -> Bool {
    try await Eventually.wait(every: Eventually.drawing, until: isDone)
    return isDone()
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

  func start() {
    press(kVK_Return, "\r", holding: .command)
  }

  func closeAndWait() async throws {
    press(kVK_Escape, "\u{1b}")
    try await until { self.sent.contains(.stepBack) }
  }

  func clickUp(_ column: CGFloat, until isDone: () -> Bool) async throws {
    let field = try #require(field)
    try await Eventually.click(
      in: panel, within: { self.region?.frame },
      along: { Eventually.up($0.minX + column, of: $0) },
      avoiding: { field },
      until: isDone
    )
  }

  static func form(
    agent: String = "aurora",
    folder: String? = blossom,
    approval: Approval = .askBeforeEdits,
    remembered: [String] = [],
    isStarting: Bool = false,
    refusal: ActingRefusal? = nil,
    inspection: FolderInspection? = nil,
    workPlace: WorkPlace = .folder,
    isMakingAWorktree: Bool = false,
    worktreeFailure: WorktreeFailure? = nil,
    made: [ShownMadeWorktree] = [],
    removed: RemovedWorktree? = nil
  ) -> ShownNewSession {
    let picked = folder.flatMap { remembered.contains($0) ? nil : [$0] } ?? []
    return ShownNewSession(
      agents: [ReplyBench.tile, borealis].map {
        OfferedAgent(tile: $0, isChosen: $0.identifier == agent)
      },
      folders: (picked + remembered).map { path in
        OfferedFolder(
          path: path,
          name: URL(fileURLWithPath: path).lastPathComponent,
          sessionCount: path == blossom ? 2 : 0,
          isChosen: path == folder,
          isRemembered: remembered.contains(path)
        )
      },
      approval: approval,
      inspection: inspection,
      worktreePlace: {
        if case .offered = inspection { return blossom + ".worktrees" }
        return nil
      }(),
      workPlace: workPlace,
      isStarting: isStarting || isMakingAWorktree,
      isMakingAWorktree: isMakingAWorktree,
      refusal: refusal,
      worktreeFailure: worktreeFailure,
      made: made,
      removed: removed
    )
  }
}

@MainActor
struct StartingTests {
  @Test func commandReturnStartsWhatWasTypedWithTheChosenAgentFolderAndApproval() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())

    #expect(bench.region?.takesTheKeyboard == true)
    bench.type("Fix the tests")
    bench.start()
    try await bench.until { !bench.starts.isEmpty }

    #expect(
      bench.sent == [
        .act(
          intent: .start(
            agentIdentifier: "aurora", folder: NewSessionBench.blossom,
            approval: .askBeforeEdits, prompt: "Fix the tests", worktreeName: ""))
      ])
  }

  @Test func anotherAgentAndApprovalChangeWhatIsSent() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    let form = NewSessionBench.form()
    try await bench.show(form)

    bench.model.choose(form.agents[1])
    bench.model.choose(.askBeforeCommands)
    #expect(
      bench.sent == [
        .chooseForNewSession(choice: .agent(agentIdentifier: "borealis")),
        .chooseForNewSession(choice: .approval(approval: .askBeforeCommands)),
      ])

    bench.update(NewSessionBench.form(agent: "borealis", approval: .askBeforeCommands))
    try await bench.untilDrawn { bench.model.shownNewSession?.approval == .askBeforeCommands }
    bench.type("Write the release notes")
    bench.start()
    try await bench.until { !bench.starts.isEmpty }

    #expect(
      bench.starts == [
        .act(
          intent: .start(
            agentIdentifier: "borealis", folder: NewSessionBench.blossom,
            approval: .askBeforeCommands, prompt: "Write the release notes", worktreeName: ""))
      ])
  }

  @Test func returnBreaksTheLineAndStartsNothing() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())

    bench.type("Fix")
    bench.press(kVK_Return, "\r")
    bench.type("it")
    try await bench.until { bench.editor?.string == "Fix\nit" }
    try await bench.closeAndWait()

    #expect(bench.editor?.string == "Fix\nit")
    #expect(bench.starts.isEmpty)
    #expect(bench.sent == [.stepBack])
  }

  @Test func nothingStartsWhileThePanelPauses() async throws {
    let bench = NewSessionBench(answerPause: 60)
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())

    bench.type("Fix the tests")
    try await bench.until { bench.editor?.string == "Fix the tests" }
    let height = bench.height
    bench.start()
    bench.model.choose(NewSessionBench.form().agents[1])
    try await bench.closeAndWait()

    #expect(bench.sent == [.stepBack])
    #expect(bench.height == height)
  }

  @Test(arguments: [true, false])
  func aBlankFieldOrNoFolderStartsNothingAndSaysWhy(isBlank: Bool) async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form(folder: isBlank ? NewSessionBench.blossom : nil))

    bench.type(isBlank ? "   " : "Fix the tests")
    try await bench.until { bench.editor?.string.isEmpty == false }
    let height = bench.height
    bench.start()
    let saysWhy = try await bench.untilDrawn { bench.height > height }
    try await bench.closeAndWait()

    #expect(saysWhy)
    #expect(bench.starts.isEmpty)
  }

  @Test func escapeSendsNothingButTheStepBackAndTheTextLeavesWithThePanel() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())

    bench.type("Fix the tests")
    try await bench.until { bench.model.newSessionDraft == "Fix the tests" }
    try await bench.closeAndWait()
    #expect(bench.sent == [.stepBack])

    try await bench.show(NewSessionBench.form())
    #expect(bench.editor?.string == "")
    #expect(bench.model.newSessionDraft == "")
  }

  @Test func aRefusalKeepsThePanelOpenWithWhatWasTypedAndSaysWhy() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form())

    bench.type("Fix the tests")
    bench.start()
    try await bench.until { !bench.starts.isEmpty }
    bench.update(NewSessionBench.form(isStarting: true))
    try await bench.until { bench.model.shownNewSession?.isStarting == true }
    let height = bench.height

    bench.update(NewSessionBench.form(refusal: .unusableFolder))
    let saysWhy = try await bench.untilDrawn { bench.height > height }

    #expect(saysWhy)
    #expect(bench.editor?.string == "Fix the tests")
    #expect(bench.region?.subject == NotchModel.newSessionSubject)
    #expect(bench.starts.count == 1)
  }

  @Test func choosingAFolderKeepsTheTextAndGivesTheKeyboardBackToTheField() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    try await bench.show(NewSessionBench.form(folder: nil))

    bench.type("Fix the tests")
    try await bench.until { bench.editor?.string == "Fix the tests" }
    let editor = try #require(bench.editor)
    try await bench.clickUp(ThemeSpacing.panelEdge + 20) {
      !bench.chooser.asked.isEmpty || !bench.sent.isEmpty
    }
    #expect(bench.chooser.asked.count == 1)
    #expect(bench.sent.isEmpty)
    try await bench.untilDrawn { bench.region?.takesTheKeyboard == false }

    bench.model.keyboardLost()
    #expect(!bench.sent.contains(.closeNewSession))

    bench.chooser.asked.first?("/Users/you/website")
    try await bench.untilDrawn { bench.region?.takesTheKeyboard == true }

    #expect(
      bench.sent.contains(.chooseForNewSession(choice: .folder(folder: "/Users/you/website"))))
    #expect(!bench.sent.contains(.closeNewSession))
    #expect(editor.string == "Fix the tests")
    #expect(bench.model.newSessionDraft == "Fix the tests")
  }

  @Test func aForgottenFolderLeavesOnlyFromItsOwnButton() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    let form = NewSessionBench.form(remembered: [NewSessionBench.blossom, "/Users/you/website"])
    try await bench.show(form)

    bench.model.forget(form.folders[1])
    #expect(bench.sent == [.act(intent: .forget(folder: "/Users/you/website"))])
  }

  @Test func theTallestFormStaysInsideTheWindowAndItsFoldersScroll() async throws {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    let remembered = (1...8).map { "/Users/you/projects/repository\($0)" }
    try await bench.show(
      NewSessionBench.form(folder: remembered[0], remembered: remembered, refusal: .crowded))
    #expect(bench.height > 0)
    #expect(bench.height <= ThemeSizes.canvas.height)

    bench.update(
      NewSessionBench.form(
        folder: remembered[0], remembered: remembered,
        inspection: .offered(
          branch: "main", commit: "1a2b3c4", hasChanges: true, hasSubmodules: true),
        workPlace: .newWorktree,
        worktreeFailure: .git(fault: .failed(said: String(repeating: "fatal: no ", count: 30))),
        made: (1...16).map {
          ShownMadeWorktree(
            path: "/Users/you/projects/repository.worktrees/worktree\($0)", name: "worktree\($0)",
            branch: "blossom/worktree\($0)", repository: "repository",
            check: .kept(keeping: .changes), isInUse: false)
        },
        removed: RemovedWorktree(name: "old", branch: "blossom/old", isBranchKept: true)))
    try await bench.untilDrawn { bench.model.shownNewSession?.made.count == 16 }

    #expect(bench.height > 0)
    #expect(bench.height <= ThemeSizes.canvas.height)
  }

  @Test(arguments: [true, false])
  func newInPeekOpensTheFormOnlyWhenTheCoreOffersIt(offers: Bool) {
    let bench = NewSessionBench()
    defer { bench.panel.orderOut(nil) }
    let peek = Peek(
      listing: .agents(groups: []),
      sessionCount: 0,
      renaming: nil,
      hasOpenedByItself: false,
      offersANewSession: offers
    )
    bench.model.show(ReplyBench.snapshot(in: .panel(panel: .peek(peek: peek))))

    let isTaken = bench.model.press(
      Keystroke(
        typed: "n", latin: "n", digitPosition: nil, holdsShift: false,
        holdsAnotherModifier: false)
    )

    #expect(isTaken == offers)
    #expect(bench.sent == (offers ? [.openNewSession] : []))
  }
}
