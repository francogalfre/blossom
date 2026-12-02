import Bridge
import Testing

@testable import Presentation

@MainActor
struct SpokenSelectionTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 0, green: 0, blue: 0),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )

  @Test func aRowOfPeekIsSaidWithItsTitleItsStateAndItsReason() {
    #expect(
      SpokenSelection.sentence(of: row(title: "Refactor the parser", badge: nil, reason: nil))
        == "Refactor the parser. Working"
    )
    #expect(
      SpokenSelection.sentence(of: row(title: nil, badge: .failed, reason: "The build broke"))
        == "Untitled session. Failed. The build broke"
    )
    #expect(
      SpokenSelection.sentence(of: row(title: "Deploy", badge: .needsYou, reason: "rm -rf build"))
        == "Deploy. Needs you. rm -rf build"
    )
  }

  @Test func aFailedRunIsSaidWithTheStageItDrawsAndNotItsReason() {
    let run = SessionRow(
      identifier: "run",
      title: "CI",
      branch: nil,
      badge: .failed,
      reason: "exit code 1",
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [Stage(name: "Test", status: .failed)],
      stage: CurrentStage(name: "Test", position: 1, count: 1),
      isSelected: true
    )

    #expect(SpokenSelection.sentence(of: run) == "CI. Failed. Stopped at Test")
  }

  @Test func aResultOfTheCommandBarIsSaidWithItsAgentAndItsWords() {
    let request = CommandResult(
      command: .showRequest(requestIdentifier: "first"),
      agent: Self.tile,
      title: "Run the tests",
      branch: nil,
      project: nil,
      isInProject: false,
      badge: nil,
      count: nil,
      isOn: false,
      isSelected: true
    )
    let settings = CommandResult(
      command: .openSettings,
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

    let refresh = CommandResult(
      command: .askPlugin(pluginIdentifier: "status", commandIdentifier: "refresh"),
      agent: nil,
      title: "Refresh",
      branch: nil,
      project: nil,
      isInProject: false,
      badge: nil,
      count: nil,
      isOn: false,
      isSelected: true
    )
    let waiting = CommandGroup(kind: .waitingForYou, results: [request])
    let blossom = CommandGroup(kind: .blossom, results: [settings])
    let plugin = CommandGroup(
      kind: .plugin(tile: PluginTile(displayName: "Status", initials: "S", logo: nil)),
      results: [refresh]
    )

    #expect(SpokenSelection.sentence(of: request, in: waiting) == "Aurora Code. Run the tests")
    #expect(SpokenSelection.sentence(of: settings, in: blossom) == "Settings")
    #expect(SpokenSelection.sentence(of: refresh, in: plugin) == "Status. Refresh")
  }

  private func row(title: String?, badge: Badge?, reason: String?) -> SessionRow {
    SessionRow(
      identifier: "row",
      title: title,
      branch: nil,
      badge: badge,
      reason: reason,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [],
      stage: nil,
      isSelected: true
    )
  }
}
