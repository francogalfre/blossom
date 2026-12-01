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

  @Test func aRequestIsSaidWithWhatItAsks() {
    let said = SpokenAnnouncement.sentence(
      RequestHeaderView.title(of: Self.tile),
      "bun run test"
    )

    #expect(said == "Aurora Code needs permission. bun run test")
  }

  private func said(_ toast: Toast) -> String {
    SpokenAnnouncement.sentence(ToastMessageView.title(of: toast), ToastMessageView.line(of: toast))
  }
}
