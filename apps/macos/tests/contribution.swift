import Bridge
import Testing

@testable import Presentation

@MainActor
struct PluginPanelModelTests {
  private static let panel = PluginPanel(
    pluginIdentifier: "tally",
    tile: PluginTile(displayName: "Tally", initials: "T", logo: nil),
    content: .shown(
      panel: PluginPanelDescription(
        title: "Tally",
        subtitle: nil,
        blocks: [.buttons(buttons: [PluginButton(label: "Add one", commandIdentifier: "add")])]
      )
    ),
    hasOpenedByItself: false
  )

  @Test func theOpenPluginPanelIsTheOneOfTheModeWithASubjectOfItsOwn() {
    let model = model()

    model.show(snapshot(in: .panel(panel: .plugin(panel: Self.panel))))

    #expect(model.shownPluginPanel == Self.panel)
    #expect(model.pluginPanelSubject == model.subject(of: Self.panel))
    var reloaded = Self.panel
    reloaded.content = .loading
    #expect(model.subject(of: reloaded) == "plugin tally")
    #expect(model.form == .panel)

    model.show(snapshot(in: .idle))

    #expect(model.shownPluginPanel == nil)
    #expect(model.pluginPanelSubject == nil)
  }

  @Test func aButtonRunsItsCommandOnlyWhenItsSubjectMayAnswer() {
    var sent: [Intent] = []
    var asked: [String] = []
    var mayAnswer = false
    let model = model(
      canAnswer: { subject in
        asked.append(subject)
        return mayAnswer
      },
      send: { sent.append($0) }
    )
    model.show(snapshot(in: .panel(panel: .plugin(panel: Self.panel))))
    let button = PluginButton(label: "Add one", commandIdentifier: "add")

    model.press(button, in: Self.panel)
    mayAnswer = true
    model.press(button, in: Self.panel)

    #expect(asked == [model.subject(of: Self.panel), model.subject(of: Self.panel)])
    #expect(
      sent == [
        .managePlugin(
          intent: .runCommand(pluginIdentifier: "tally", commandIdentifier: "add")
        )
      ]
    )
  }

  @Test func closingSendsTheIntentAndChangesNothingByItself() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.show(snapshot(in: .panel(panel: .plugin(panel: Self.panel))))

    model.closePluginPanel()

    #expect(sent == [.managePlugin(intent: .closePanel)])
    #expect(model.shownPluginPanel == Self.panel)
  }

  @Test func peekShowsOnlyThePluginsThatHaveSomethingToSay() {
    let model = model()
    let quiet = plugin("quiet", indicator: nil, hasPanel: true)
    let tally = plugin(
      "tally", indicator: PluginIndicator(label: "Tally", value: "3"), hasPanel: true)

    model.show(snapshot(in: .idle, plugins: [quiet, tally], round: 2))

    #expect(model.indicatingPlugins == [tally])
    #expect(model.indicatorRound == 2)
  }

  @Test func aChipOpensThePanelOfItsPluginOnlyWhenItHasOne() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let tally = plugin(
      "tally", indicator: PluginIndicator(label: "Tally", value: "3"), hasPanel: true)
    let count = plugin(
      "count", indicator: PluginIndicator(label: "Count", value: "1"), hasPanel: false)

    #expect(model.hasAPanel(tally))
    #expect(!model.hasAPanel(count))
    model.openPanel(of: tally)

    #expect(sent == [.managePlugin(intent: .openPanel(pluginIdentifier: "tally"))])
  }

  @Test func theAppReportsThatTheRoundItHeldAged() {
    var reported: [Signal] = []
    let model = NotchModel(
      isArmed: { _ in true },
      canAnswer: { _ in true },
      canBeChosen: { _ in false },
      send: { _ in },
      report: { reported.append($0) },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )

    model.indicatorsAged(4)

    #expect(reported == [.pluginIndicatorsAged(round: 4)])
  }

  @Test func aCommandOfAPluginRunsFromTheBarAsAnIntentOnly() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let command = Command.askPlugin(pluginIdentifier: "tally", commandIdentifier: "add")
    let opening = Command.openPluginPanel(pluginIdentifier: "tally")
    let bar = CommandBar(
      query: "",
      groups: [
        CommandGroup(
          kind: .plugin(tile: Self.panel.tile),
          results: [command, opening].map {
            CommandResult(
              command: $0, agent: nil, title: nil, branch: nil, project: nil, isInProject: false,
              badge: nil, count: nil, isOn: false, isSelected: false)
          }
        )
      ]
    )
    model.show(snapshot(in: .command(bar: bar)))

    model.run(command)
    model.run(opening)
    model.run(.askPlugin(pluginIdentifier: "tally", commandIdentifier: "reset"))

    #expect(sent == [.runCommand(command: command), .runCommand(command: opening)])
  }

  private func plugin(_ identifier: String, indicator: PluginIndicator?, hasPanel: Bool) -> Plugin {
    Plugin(
      identifier: identifier,
      isEnabled: true,
      status: .loaded(
        description: PluginDescription(
          tile: PluginTile(displayName: identifier, initials: "", logo: nil),
          contributions: Contributions(hasIndicator: true, commands: [], hasPanel: hasPanel)
        )
      ),
      indicator: indicator,
      unavailability: nil,
      permissions: []
    )
  }

  private func model(
    canAnswer: @escaping (String) -> Bool = { _ in true },
    send: @escaping (Intent) -> Void = { _ in }
  ) -> NotchModel {
    NotchModel(
      isArmed: { _ in true },
      canAnswer: canAnswer,
      canBeChosen: { _ in false },
      send: send,
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
  }

  private func snapshot(
    in mode: Mode,
    plugins: [Plugin] = [],
    round: UInt64 = 0
  ) -> Snapshot {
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
      plugins: plugins,
      pluginRejection: nil,
      pluginIndicatorRound: round,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
