import Bridge
import CoreGraphics
import Foundation
import Testing

@testable import Presentation

@MainActor
struct NotchModelTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 0, green: 0, blue: 0),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let shortcut = Shortcut(
    key: "Space",
    holdsCommand: false,
    holdsControl: false,
    holdsOption: true,
    holdsShift: false
  )
  private static let agent = IntroducedAgent(
    adapter: .claude,
    tile: tile,
    installation: .found,
    isMarked: true
  )
  private static let welcome = Introduction(
    step: .welcome,
    position: 1,
    count: 3,
    agents: [agent],
    chosen: [],
    shortcut: shortcut
  )
  private let ear = Ear(tiles: [NotchModelTests.tile], overflowCount: 0, badge: .needsYou)
  private let request = PendingRequest(
    identifier: "first",
    agent: NotchModelTests.tile,
    source: RequestSource(adapterName: nil, position: nil, isLookalike: true),
    description: "bun run test",
    kind: .permission(
      description: RequestDescription(parts: [], isCut: false, hasMarks: false), options: [],
      content: nil)
  )
  private let toast = Toast(
    identifier: 7,
    arrival: 7,
    holdMilliseconds: 4000,
    isHeld: false,
    content: .session(
      agent: NotchModelTests.tile, badge: .done, line: nil, stage: nil, isRun: false,
      workedSeconds: nil)
  )
  private let peek = Peek(
    listing: .agents(groups: [
      PeekGroup(
        agent: NotchModelTests.tile,
        sessionCount: 2,
        entries: [
          .session(row: NotchModelTests.row("first", isSelected: false)),
          .session(row: NotchModelTests.row("second", isSelected: true)),
        ],
        limits: []
      )
    ]),
    sessionCount: 2,
    renaming: nil,
    hasOpenedByItself: true
  )

  @Test func theRequestOfTheModeIsTheOneShown() {
    let model = model()
    let shown = ShownRequest(
      request: request,
      position: 2,
      count: 3,
      nextAgent: Self.tile,
      hasOpenedByItself: true,
      returnsToTheInbox: false
    )

    model.show(snapshot(in: .panel(panel: .request(request: shown))))

    #expect(model.shownRequest == shown)
    #expect(model.shownToast == nil)
    #expect(model.form == .panel)
    #expect(model.visibleEar == ear)
  }

  @Test func theToastOfTheModeIsTheOneShown() {
    let model = model()

    model.show(snapshot(in: .toast(toast: toast)))

    #expect(model.shownToast == toast)
    #expect(model.shownRequest == nil)
    #expect(model.form == .toast)
  }

  @Test func theOtherModesDrawTheEar() {
    let model = model()

    model.show(snapshot(in: .idle))

    #expect(model.shownRequest == nil)
    #expect(model.shownToast == nil)
    #expect(model.shownLive == nil)
    #expect(model.form == .ear)
    #expect(model.visibleEar == ear)
  }

  @Test func theLiveSessionOfTheModeIsShownWithItsOwnForm() {
    let model = model()
    let session = LiveSession(
      agent: Self.tile,
      spokenActivity: "Running the tests",
      progress: SessionProgress(completed: 118, total: 240, fraction: 118.0 / 240.0),
      sinceEpochMilliseconds: 0,
      stage: nil,
      othersWorking: 0
    )

    model.show(snapshot(in: .live(session: session)))

    #expect(model.shownLive == session)
    #expect(model.form == .live)
  }

  @Test func aLiveSideNeverPassesAThirdOfTheSpaceBesideTheNotchNorTheCanvas() {
    let model = model()
    model.notchSize = CGSize(width: 180, height: 32)

    model.notchSideSpace = 300

    #expect(model.liveSideLimit == 100)

    model.notchSideSpace = 3000

    #expect(model.liveSideLimit == (ThemeSizes.canvas.width - 180) / 2)
  }

  @Test func theMenuIsNoWiderThanTheCanvasLeavesBesideTheNotch() {
    let model = model()

    model.notchSize = CGSize(width: 190, height: 32)

    #expect(model.menuWidth == ThemeSizes.menuWidth)

    model.notchSize = CGSize(width: 300, height: 32)

    #expect(model.menuWidth == (ThemeSizes.canvas.width - 300) / 2)
  }

  @Test func peekOfTheModeIsShownAsAPanel() {
    let model = model()

    model.show(snapshot(in: .panel(panel: .peek(peek: peek))))

    #expect(model.shownPeek == peek)
    #expect(model.shownRequest == nil)
    #expect(model.form == .panel)
  }

  @Test func theDetailOfTheModeIsShownAsAPanel() {
    let model = model()
    let detail = SessionDetail(
      agent: Self.tile,
      row: Self.row("first", isSelected: false),
      canBeDismissed: true,
      webAddress: nil,
      canJumpToTerminal: false,
      context: [],
      steps: [],
      output: [],
      limits: []
    )

    model.show(snapshot(in: .panel(panel: .detail(detail: detail))))

    #expect(model.shownDetail == detail)
    #expect(model.shownPeek == nil)
    #expect(model.form == .panel)
  }

  @Test func backAndDismissAreSentAsIntents() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let detail = SessionDetail(
      agent: Self.tile,
      row: Self.row("first", isSelected: false),
      canBeDismissed: true,
      webAddress: nil,
      canJumpToTerminal: false,
      context: [],
      steps: [],
      output: [],
      limits: []
    )

    model.showSessions()
    model.dismiss(detail)

    #expect(sent == [.showSessions, .dismissSession(sessionIdentifier: "first")])
  }

  @Test func aDismissalDuringThePauseSendsNothing() {
    var sent: [Intent] = []
    var asked: [String] = []
    let model = model(
      answers: { subject in
        asked.append(subject)
        return false
      },
      send: { sent.append($0) }
    )
    let detail = SessionDetail(
      agent: Self.tile,
      row: Self.row("second", isSelected: false),
      canBeDismissed: true,
      webAddress: nil,
      canJumpToTerminal: false,
      context: [],
      steps: [],
      output: [],
      limits: []
    )

    model.dismiss(detail)

    #expect(sent.isEmpty)
    #expect(asked == ["second"])
  }

  @Test func theWebAddressOpensOnlyAfterThePause() {
    var asked: [String] = []
    var isPaused = true
    var opened: [URL] = []
    let model = model(answers: { subject in
      asked.append(subject)
      return !isPaused
    })
    let detail = SessionDetail(
      agent: Self.tile,
      row: Self.row("run", isSelected: false),
      canBeDismissed: false,
      webAddress: "https://example.com/nimbus/run",
      canJumpToTerminal: false,
      context: [],
      steps: [],
      output: [],
      limits: []
    )

    model.openInBrowser(detail) { opened.append($0) }
    isPaused = false
    model.openInBrowser(detail) { opened.append($0) }

    #expect(asked == ["run", "run"])
    #expect(opened == [URL(string: "https://example.com/nimbus/run")])
  }

  @Test func theRestingPointerTheRowsAndTheSelectionAreSentAsIntents() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.show(snapshot(in: .panel(panel: .peek(peek: peek))))

    model.pointerRested()
    model.selectNextRow()
    model.selectPreviousRow()
    model.open(Self.row("first", isSelected: false))
    model.chooseSelectedRow()
    model.pointerLeft()

    #expect(
      sent == [
        .restPointer,
        .selectNextRow,
        .selectPreviousRow,
        .openSession(sessionIdentifier: "first"),
        .chooseSelectedRow,
        .movePointerAway,
      ]
    )
  }

  @Test func theAccentFollowsThePreferences() {
    let model = model()

    model.show(snapshot(in: .idle))

    #expect(model.accent == .sky)
  }

  @Test func theMenuOfTheModeHasItsOwnForm() {
    let model = model()
    let menu = EarMenu(dismissibleCount: 2, hidesUntilNeeded: true)

    model.show(snapshot(in: .panel(panel: .menu(menu: menu))))

    #expect(model.shownMenu == menu)
    #expect(model.form == .menu)
  }

  @Test func theItemsOfTheMenuSendIntentsOrReachTheApp() {
    var sent: [Intent] = []
    var settingsOpenings = 0
    var terminations = 0
    let model = model(
      send: { sent.append($0) },
      showSettings: { settingsOpenings += 1 },
      terminate: { terminations += 1 }
    )

    model.secondaryPressed()
    model.dismissFinishedSessions()
    model.hideUntilNeeded(true)
    model.closeMenu()
    model.openSettings()
    model.quit()

    #expect(
      sent == [
        .openMenu,
        .dismissFinishedSessions,
        .changePreference(change: .hidesUntilNeeded(hidesUntilNeeded: true)),
        .closeMenu,
      ]
    )
    #expect(settingsOpenings == 1)
    #expect(terminations == 1)
  }

  @Test func theIntroductionOfTheModeIsShownAsAPanel() {
    let model = model()
    let introduction = Introduction(
      step: .agents,
      position: 2,
      count: 3,
      agents: [Self.agent],
      chosen: [Self.tile],
      shortcut: Self.shortcut
    )

    model.show(snapshot(in: .panel(panel: .introduction(introduction: introduction))))

    #expect(model.shownIntroduction == introduction)
    #expect(model.shownRequest == nil)
    #expect(model.form == .panel)
  }

  @Test func theIntroductionIsMovedMarkedAndClosedWithIntents() {
    var sent: [Intent] = []
    var asked: [String] = []
    let model = model(
      answers: { subject in
        asked.append(subject)
        return true
      },
      send: { sent.append($0) }
    )
    model.show(snapshot(in: .panel(panel: .introduction(introduction: Self.welcome))))

    model.continueIntroduction()
    model.mark(Self.agent, isMarked: false)
    model.closeIntroduction()

    #expect(
      sent == [
        .continueIntroduction,
        .manageConnection(intent: .mark(adapter: .claude, isMarked: false)),
        .closeIntroduction,
      ]
    )
    #expect(asked == ["introduction 1", "introduction 1"])
  }

  @Test func voiceOverChoosesOnTheIntroductionWithoutThePointerButNotDuringThePause() {
    var sent: [Intent] = []
    let model = model(canAnswer: false, canBeChosen: true, send: { sent.append($0) })
    model.show(snapshot(in: .panel(panel: .introduction(introduction: Self.welcome))))

    model.mark(Self.agent, isMarked: false)
    model.continueIntroduction()
    model.mark(Self.agent, isMarked: false, isChosenWithVoiceOver: true)
    model.continueIntroduction(isChosenWithVoiceOver: true)

    #expect(
      sent == [
        .manageConnection(intent: .mark(adapter: .claude, isMarked: false)),
        .continueIntroduction,
      ]
    )

    let paused = self.model(canAnswer: false, canBeChosen: false, send: { sent.append($0) })
    paused.show(snapshot(in: .panel(panel: .introduction(introduction: Self.welcome))))
    paused.continueIntroduction(isChosenWithVoiceOver: true)
    #expect(sent.count == 2)
  }

  @Test func duringThePauseAStepIsNotPassedAndNoAgentIsMarked() {
    var sent: [Intent] = []
    let model = model(canAnswer: false, send: { sent.append($0) })
    model.show(snapshot(in: .panel(panel: .introduction(introduction: Self.welcome))))

    model.continueIntroduction()
    model.mark(Self.agent, isMarked: false)
    model.closeIntroduction()

    #expect(sent == [.closeIntroduction])
  }

  @Test func theEarIsNotDrawnWhileHiddenOrWithoutTiles() {
    let model = model()

    model.show(snapshot(in: .hidden))

    #expect(model.isHidden)
    #expect(model.visibleEar == nil)

    model.show(
      Snapshot(
        mode: .idle,
        ear: Ear(tiles: [], overflowCount: 0, badge: nil),
        cue: nil,
        tap: nil,
        preferences: preferences,
        adapters: [],
        hasUnsavedConfiguration: false,
        catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
        adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
        repositories: .closed
      )
    )

    #expect(!model.isHidden)
    #expect(model.visibleEar == nil)
  }

  @Test func thePointerTheNextRequestAndLaterAreSentAsIntents() {
    var sent: [Intent] = []
    let model = model(canAnswer: false, send: { sent.append($0) })

    model.pointerEngaged()
    model.showNextRequest(after: request)
    model.putOff()

    #expect(
      sent == [.engagePointer, .showNextRequest(requestIdentifier: "first"), .putOffRequest]
    )
  }

  @Test func theNextRequestIsShownOnlyWhileTheKeysAreArmedForTheShownOne() {
    var sent: [Intent] = []
    var asked: [String] = []
    let model = model(
      isArmed: { subject in
        asked.append(subject)
        return false
      },
      send: { sent.append($0) }
    )

    model.showNextRequest(after: request)

    #expect(sent.isEmpty)
    #expect(asked == ["first"])
  }

  @Test func anAnswerAsksWithTheRequestItAnswers() {
    var asked: [String] = []
    let model = model(answers: { subject in
      asked.append(subject)
      return false
    })

    model.answer(request, with: "allow")

    #expect(asked == ["first"])
  }

  @Test func anAnswerSendsTheOptionWhileAnswersAreNotPaused() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })

    model.answer(request, with: "allow")

    #expect(sent == [.resolveRequest(requestIdentifier: "first", optionIdentifier: "allow")])
  }

  @Test func anAnswerDuringThePauseSendsNothing() {
    var sent: [Intent] = []
    let model = model(canAnswer: false, send: { sent.append($0) })

    model.answer(request, with: "allow")

    #expect(sent.isEmpty)
  }

  @Test func aToastThatWasHeldIsReportedWithItsIdentifier() {
    var reported: [Signal] = []
    let model = model(report: { reported.append($0) })

    model.toastHeld(toast)

    #expect(reported == [.toastElapsed(toastIdentifier: 7)])
  }

  @Test func aTapIsPlayedOnceAndDoesNotTakeThePlaceOfACue() {
    var played: [Cue] = []
    let model = model(play: { played.append($0) })
    let failure = Cue(number: 4, sound: .failed, playsHaptic: true)
    let tap = Cue(number: 1, sound: nil, playsHaptic: true)

    model.show(snapshot(in: .idle, cue: failure, tap: tap))
    model.show(snapshot(in: .idle, cue: failure, tap: tap))

    #expect(played == [failure, tap])
    #expect(model.playedCueNumber == 4)
  }

  @Test func aCueThatWasHeldIsReportedWithItsNumber() {
    var reported: [Signal] = []
    let model = model(report: { reported.append($0) })

    model.cueHeld(3)

    #expect(reported == [.cueElapsed(number: 3)])
  }

  @Test func aCueIsPlayedOnceHoweverManySnapshotsCarryIt() {
    var played: [Cue] = []
    let model = model(play: { played.append($0) })
    let first = Cue(number: 1, sound: nil, playsHaptic: true)
    let second = Cue(number: 2, sound: .needsYou, playsHaptic: true)

    model.show(snapshot(in: .idle))

    #expect(played.isEmpty)

    model.show(snapshot(in: .toast(toast: toast), cue: first))
    model.show(snapshot(in: .idle, cue: first))

    #expect(played == [first])

    model.show(snapshot(in: .idle, cue: second))

    #expect(played == [first, second])
    #expect(model.playedCueNumber == 2)
  }

  private func model(
    canAnswer: Bool = true,
    canBeChosen: Bool = false,
    isArmed: @escaping (String) -> Bool = { _ in true },
    answers: ((String) -> Bool)? = nil,
    send: @escaping (Intent) -> Void = { _ in },
    report: @escaping (Signal) -> Void = { _ in },
    play: @escaping (Cue) -> Void = { _ in },
    showSettings: @escaping () -> Void = {},
    terminate: @escaping () -> Void = {}
  ) -> NotchModel {
    NotchModel(
      isArmed: isArmed,
      canAnswer: answers ?? { _ in canAnswer },
      canBeChosen: { _ in canBeChosen },
      send: send,
      report: report,
      play: play,
      showSettings: showSettings,
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: terminate
    )
  }

  private static func row(_ identifier: String, isSelected: Bool) -> SessionRow {
    SessionRow(
      identifier: identifier,
      title: nil,
      branch: nil,
      badge: nil,
      reason: nil,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [],
      stage: nil,
      isSelected: isSelected
    )
  }

  private func snapshot(in mode: Mode, cue: Cue? = nil, tap: Cue? = nil) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: ear,
      cue: cue,
      tap: tap,
      preferences: preferences,
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }

  private var preferences: Preferences {
    Preferences(
      opensAtLogin: true,
      screen: .builtIn,
      hidesInFullScreen: true,
      countsAppsThatFillTheScreen: false,
      hidesUntilNeeded: false,
      scheme: .system,
      accent: .sky,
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
    )
  }
}
