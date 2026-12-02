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
    let done = Toast(
      identifier: 1, agent: Self.tile, badge: .done, line: nil, stage: nil, isRun: false)
    let failed = Toast(
      identifier: 2,
      agent: Self.tile,
      badge: .failed,
      line: "The build broke",
      stage: nil,
      isRun: false
    )

    let waiting = Toast(
      identifier: 3, agent: Self.tile, badge: .needsYou, line: nil, stage: nil, isRun: false)

    #expect(said(done) == "Aurora Code is done. It is your turn")
    #expect(said(waiting) == "Aurora Code needs you. It is waiting for you")
    #expect(said(failed) == "Aurora Code failed. The build broke")
  }

  @Test func aRunIsSaidWithTheStageWhereItStoppedOrAsFinished() {
    let stopped = Toast(
      identifier: 4,
      agent: Self.tile,
      badge: .failed,
      line: "The build broke",
      stage: "Package",
      isRun: true
    )
    let finished = Toast(
      identifier: 5, agent: Self.tile, badge: .done, line: nil, stage: nil, isRun: true)

    #expect(said(stopped) == "Aurora Code failed. Stopped at Package")
    #expect(said(finished) == "Aurora Code is done. The run finished")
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
        description: RequestDescription(parts: [], isCut: false, hasMarks: false), options: [])
    )
    let question = PendingRequest(
      identifier: "second",
      agent: Self.tile,
      source: RequestSource(adapterName: "Aurora", position: 1, isLookalike: false),
      description: "Which database should I use?",
      kind: .question(options: [QuestionOption(identifier: "sqlite", name: "SQLite", key: nil)])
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

  private func said(_ toast: Toast) -> String {
    SpokenAnnouncement.sentence(ToastMessageView.title(of: toast), ToastMessageView.line(of: toast))
  }
}
