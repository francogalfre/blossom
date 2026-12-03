import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct ProjectTests {
  private static let tile = Tile(
    identifier: "actions",
    displayName: "GitHub Actions",
    initials: "GA",
    background: TileColor(red: 31, green: 35, blue: 40),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let project = Project(agentIdentifier: "actions", name: "blossom")
  private static let runs = ["ci", "test", "lint"]
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func aClickOnTheHeaderOfAProjectAsksToOpenIt() async throws {
    let window = PeekWindow(tiles: [Self.tile])
    defer { window.close() }

    try await window.show(Self.peek(isOpen: false))
    try await Eventually.click(
      in: window.surface, within: { window.region },
      along: { region in
        [
          CGPoint(
            x: region.midX,
            y: region.maxY
              - (ThemeSpacing.footerTop + ThemeSizes.keycap + ThemeSpacing.footerBottom
                + ThemeSpacing.listVertical + ThemeSizes.row / 2))
        ]
      },
      until: { !window.sent.isEmpty }
    )

    #expect(window.sent == [.toggleProject(project: Self.project)])
  }

  @Test func anOpenProjectGrowsTheRegionToItsLastRowAndAClickThereOpensIt() async throws {
    let window = PeekWindow(tiles: [Self.tile])
    defer { window.close() }

    try await window.show(Self.peek(isOpen: false))
    let closed = try #require(window.region)
    try await window.update(Self.peek(isOpen: true)) {
      ($0.region?.height ?? 0) > closed.height + ThemeSizes.tallRow * 2
    }
    let open = try #require(window.region)

    let clicked = try await Eventually.click(
      in: window.surface, within: { window.region },
      along: { Eventually.up(canvas.midX, of: $0) },
      until: { window.sent.contains(where: { Self.opensASession($0) }) }
    )

    #expect(open.height > closed.height + ThemeSizes.tallRow * 2)
    #expect(open.contains(CGPoint(x: canvas.midX, y: canvas.height - (clicked?.y ?? 0))))
    #expect(
      window.sent.first(where: { Self.opensASession($0) })
        == .openSession(sessionIdentifier: "lint"))
  }

  @Test func voiceOverReadsTheProjectItsCountItsStateAndWhetherItIsOpen() {
    let summary = Self.summary(isOpen: false)
    let failed = ProjectSummary(
      project: Self.project,
      sessionCount: 3,
      isRun: true,
      badge: .failed,
      stage: nil,
      failedCount: 1,
      isOpen: true
    )

    #expect(ProjectWords.spoken(of: summary) == "blossom, 3 runs. 3 of 4. Closed")
    #expect(ProjectWords.spoken(of: failed) == "blossom, 3 runs. 1 failed. Open")
  }

  private static func opensASession(_ intent: Intent) -> Bool {
    if case .openSession = intent { return true }
    return false
  }

  private static func peek(isOpen: Bool) -> Peek {
    let rows = isOpen ? runs.map { row($0) } : []
    let project = ProjectRow(summary: summary(isOpen: isOpen), isSelected: false, rows: rows)
    return Peek(
      listing: .agents(groups: [
        PeekGroup(agent: tile, sessionCount: 3, entries: [.project(project: project)], limits: [])
      ]),
      sessionCount: 3,
      renaming: nil,
      hasOpenedByItself: false
    )
  }

  private static func summary(isOpen: Bool) -> ProjectSummary {
    ProjectSummary(
      project: project,
      sessionCount: UInt32(runs.count),
      isRun: true,
      badge: nil,
      stage: CurrentStage(name: "Package", position: 3, count: 4),
      failedCount: 0,
      isOpen: isOpen
    )
  }

  private static func row(_ identifier: String) -> SessionRow {
    SessionRow(
      identifier: identifier,
      title: identifier,
      branch: "main",
      badge: nil,
      reason: nil,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: ["Build", "Test", "Package", "Deploy"].enumerated().map { index, name in
        Stage(name: name, status: index < 2 ? .completed : index == 2 ? .working : .pending)
      },
      stage: CurrentStage(name: "Package", position: 3, count: 4),
      isSelected: false
    )
  }
}
