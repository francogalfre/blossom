import Bridge
import Testing

@testable import Presentation

@MainActor
struct SpokenAnnouncementTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 0, green: 0, blue: 0),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )

  @Test func aToastIsSaidAsItReads() {
    let done = Self.toast(1, badge: .done)
    let failed = Self.toast(2, badge: .failed, line: "The build broke")
    let waiting = Self.toast(3, badge: .needsYou)

    #expect(said(done) == "Aurora Code is done. It is your turn")
    #expect(said(waiting) == "Aurora Code needs you. It is waiting for you")
    #expect(said(failed) == "Aurora Code failed. The build broke")
  }

  @Test func aToastOfDoneSaysHowLongItsSessionWorked() {
    let minutes = Self.toast(6, badge: .done, workedSeconds: 750)
    let seconds = Self.toast(7, badge: .done, workedSeconds: 45)
    let hours = Self.toast(8, badge: .done, workedSeconds: 3_930)

    #expect(said(minutes) == "Aurora Code is done · 12 min. It is your turn")
    #expect(said(seconds) == "Aurora Code is done · 45 sec. It is your turn")
    #expect(said(hours) == "Aurora Code is done · 1 hr 5 min. It is your turn")
  }

  @Test func aRunIsSaidWithTheStageWhereItStoppedOrAsFinished() {
    let stopped = Self.toast(
      4, badge: .failed, line: "The build broke", stage: "Package", isRun: true)
    let finished = Self.toast(5, badge: .done, isRun: true)

    #expect(said(stopped) == "Aurora Code failed. Stopped at Package")
    #expect(said(finished) == "Aurora Code is done. The run finished")
  }

  @Test func anAlertIsSaidAsComingFromItsPlugin() {
    let tile = PluginTile(displayName: "Focus", initials: "F", logo: nil)
    let detailed = Toast(
      identifier: 9, arrival: 9, holdMilliseconds: 4000, isHeld: false,
      content: .alert(
        pluginIdentifier: "focus", tile: tile, title: "Focus is over",
        detail: "Take 5 minutes."))
    let short = Toast(
      identifier: 10, arrival: 10, holdMilliseconds: 4000, isHeld: false,
      content: .alert(pluginIdentifier: "focus", tile: tile, title: "Break is over", detail: nil))

    #expect(said(detailed) == "Focus, a plugin: Focus is over. Take 5 minutes.")
    #expect(said(short) == "Focus, a plugin: Break is over")
  }

  @Test func aStepOfTheIntroductionIsSaidWithItsPlace() {
    let shortcut = Shortcut(
      key: "Space", holdsCommand: false, holdsControl: false, holdsOption: true, holdsShift: false)
    let welcome = Introduction(
      step: .welcome, position: 1, count: 3, agents: [], chosen: [], shortcut: shortcut)
    let keyboard = Introduction(
      step: .keyboard, position: 3, count: 3, agents: [], chosen: [], shortcut: shortcut)

    let saidWelcome = SpokenAnnouncement.sentence(
      IntroductionView.caption(of: welcome),
      IntroductionView.heading(of: welcome)
    )
    let saidKeyboard = SpokenAnnouncement.sentence(
      IntroductionView.caption(of: keyboard),
      IntroductionView.heading(of: keyboard)
    )

    #expect(saidWelcome == "Welcome · 1 of 3. Blossom lives up here")
    #expect(saidKeyboard == "Keyboard · 3 of 3. Press Option Space")
  }

  @Test func aRequestIsSaidWithWhatItAsks() {
    let permission = PendingRequest(
      identifier: "first",
      agent: Self.tile,
      source: RequestSource(adapterName: "Aurora", position: 1, isLookalike: false),
      description: "bun run test",
      kind: .permission(
        description: RequestDescription(parts: [], isCut: false, hasMarks: false), options: [],
        content: nil)
    )
    let question = PendingRequest(
      identifier: "second",
      agent: Self.tile,
      source: RequestSource(adapterName: "Aurora", position: 1, isLookalike: false),
      description: "Which database should I use?",
      kind: .question(questions: [
        AskedQuestion(
          text: "Which database should I use?",
          options: [QuestionOption(identifier: "sqlite", name: "SQLite", key: nil)],
          typingKey: nil
        )
      ])
    )

    let saidPermission = SpokenAnnouncement.sentence(
      RequestPanelView.heading(of: permission),
      permission.description
    )
    let saidQuestion = SpokenAnnouncement.sentence(
      RequestPanelView.heading(of: question),
      question.description
    )

    #expect(
      saidPermission
        == "Aurora Code needs permission. From adapter 1 in Agents settings, “Aurora”. bun run test"
    )
    #expect(
      saidQuestion
        == "Aurora Code asks. From adapter 1 in Agents settings, “Aurora”. Which database should I use?"
    )
  }

  @Test func aRequestOfALookalikeOrOfAnUnnamedAdapterSaysSo() {
    let lookalike = RequestSource(adapterName: "Codex, adapter 1", position: 2, isLookalike: true)
    let unnamed = RequestSource(adapterName: nil, position: nil, isLookalike: true)

    #expect(
      RequestSourceView.sentence(of: lookalike)
        == "An agent of another adapter looks the same. From adapter 2 in Agents settings, “Codex, adapter 1”"
    )
    #expect(RequestSourceView.sentence(of: unnamed) == "From an adapter Blossom cannot name")
  }

  private static func toast(
    _ identifier: UInt64,
    badge: Badge,
    line: String? = nil,
    stage: String? = nil,
    isRun: Bool = false,
    workedSeconds: UInt64? = nil
  ) -> Toast {
    Toast(
      identifier: identifier,
      arrival: identifier,
      holdMilliseconds: 4000,
      isHeld: false,
      content: .session(
        agent: tile,
        badge: badge,
        line: line,
        stage: stage,
        isRun: isRun,
        workedSeconds: workedSeconds
      )
    )
  }

  private func said(_ toast: Toast) -> String {
    ToastMessageView.spoken(of: toast)
  }
}
