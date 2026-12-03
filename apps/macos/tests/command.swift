import Bridge
import Testing

@testable import Presentation

@MainActor
struct CommandBarModelTests {
  private static let settings = CommandResult(
    command: .openSettings,
    agent: nil,
    title: nil,
    branch: nil,
    project: nil,
    isInProject: false,
    badge: nil,
    count: nil,
    isOn: false,
    isSelected: false
  )
  private static let quit = CommandResult(
    command: .quit,
    agent: nil,
    title: nil,
    branch: nil,
    project: nil,
    isInProject: false,
    badge: nil,
    count: nil,
    isOn: false,
    isSelected: true
  )
  private let bar = CommandBar(
    query: "",
    groups: [
      Bridge.CommandGroup(
        kind: .blossom, results: [CommandBarModelTests.settings, CommandBarModelTests.quit])
    ]
  )

  private let unselected = CommandBar(
    query: "set",
    groups: [Bridge.CommandGroup(kind: .blossom, results: [CommandBarModelTests.settings])]
  )
  private let everything = CommandBar(
    query: "",
    groups: [
      Bridge.CommandGroup(
        kind: .waitingForYou,
        results: [CommandBarModelTests.result(.showRequest(requestIdentifier: "tests"))]
      ),
      Bridge.CommandGroup(
        kind: .sessions,
        results: [CommandBarModelTests.result(.openSession(sessionIdentifier: "first"))]
      ),
      Bridge.CommandGroup(
        kind: .blossom,
        results: [
          CommandBarModelTests.result(.dismissFinishedSessions),
          CommandBarModelTests.settings,
          CommandBarModelTests.result(.hideUntilNeeded),
        ]
      ),
    ]
  )

  @Test func theBarOfTheModeIsTheOneShown() {
    let model = model()

    model.show(snapshot(in: .command(bar: bar)))

    #expect(model.shownCommandBar == bar)
    #expect(model.form == .command)
    #expect(model.shownPeek == nil)
  }

  @Test func typingMovingAndClosingAreIntents() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })

    model.search("aurora")
    model.selectNextCommand()
    model.selectPreviousCommand()
    model.closeCommandBar()

    #expect(
      sent == [
        .searchCommands(query: "aurora"),
        .selectNextCommand,
        .selectPreviousCommand,
        .closeCommandBar,
      ]
    )
  }

  @Test func theLeftArrowMovesInTheQueryAndAsksForBackEverywhereElse() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })

    model.show(snapshot(in: .command(bar: bar)))
    #expect(!model.goBack())
    #expect(sent.isEmpty)

    model.show(snapshot(in: .idle))
    #expect(model.goBack())
    #expect(sent == [.showSessions])
  }

  @Test func escAsksTheCoreToStepBackInTheBarAsAnywhere() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })

    model.show(snapshot(in: .command(bar: bar)))
    model.stepBack()

    #expect(sent == [.stepBack])
  }

  @Test func returnRunsTheSelectedResultAndNothingWithoutOne() {
    var sent: [Intent] = []
    var quits = 0
    let model = model(send: { sent.append($0) }, terminate: { quits += 1 })

    model.show(snapshot(in: .idle))
    model.runSelectedCommand()
    model.show(snapshot(in: .command(bar: unselected)))
    model.runSelectedCommand()

    #expect(sent.isEmpty)
    #expect(quits == 0)

    model.show(snapshot(in: .command(bar: bar)))
    model.runSelectedCommand()

    #expect(sent == [.runCommand(command: .quit)])
    #expect(quits == 1)
  }

  @Test func runningSettingsOpensTheSettingsAndTheRestOnlySendTheIntent() {
    var sent: [Intent] = []
    var openings = 0
    var quits = 0
    let model = model(
      send: { sent.append($0) },
      showSettings: { openings += 1 },
      terminate: { quits += 1 }
    )

    model.show(snapshot(in: .command(bar: everything)))
    model.run(.openSettings)
    model.run(.showRequest(requestIdentifier: "tests"))
    model.run(.openSession(sessionIdentifier: "first"))
    model.run(.dismissFinishedSessions)
    model.run(.hideUntilNeeded)

    #expect(
      sent == [
        .runCommand(command: .openSettings),
        .runCommand(command: .showRequest(requestIdentifier: "tests")),
        .runCommand(command: .openSession(sessionIdentifier: "first")),
        .runCommand(command: .dismissFinishedSessions),
        .runCommand(command: .hideUntilNeeded),
      ]
    )
    #expect(openings == 1)
    #expect(quits == 0)
  }

  @Test func aCommandTheBarNoLongerListsDoesNothing() {
    var sent: [Intent] = []
    var openings = 0
    let model = model(send: { sent.append($0) }, showSettings: { openings += 1 })

    model.run(.openSettings)
    model.show(snapshot(in: .command(bar: unselected)))
    model.run(.hideUntilNeeded)

    #expect(sent.isEmpty)
    #expect(openings == 0)
  }

  private func model(
    send: @escaping (Intent) -> Void = { _ in },
    showSettings: @escaping () -> Void = {},
    terminate: @escaping () -> Void = {}
  ) -> NotchModel {
    NotchModel(
      isArmed: { _ in true },
      canAnswer: { _ in true },
      canBeChosen: { _ in false },
      send: send,
      report: { _ in },
      play: { _ in },
      showSettings: showSettings,
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: terminate
    )
  }

  private static func result(_ command: Command) -> CommandResult {
    CommandResult(
      command: command,
      agent: nil,
      title: nil,
      branch: nil,
      project: nil,
      isInProject: false,
      badge: nil,
      count: nil,
      isOn: false,
      isSelected: false
    )
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [], overflowCount: 0, badge: nil),
      cue: nil,
      tap: nil,
      preferences: Preferences(
        opensAtLogin: false,
        screen: .builtIn,
        hidesInFullScreen: true,
        countsAppsThatFillTheScreen: false,
        hidesUntilNeeded: false,
        scheme: .system,
        accent: .bloom,
        playsNeedsYouSound: true,
        playsFailedSound: true,
        playsDoneSound: false,
        playsHaptics: true,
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
