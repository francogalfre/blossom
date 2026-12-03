import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct DoingTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 85, blue: 61),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let longActivity = String(
    String(repeating: "Reading every file of the reducer and its tests ", count: 7).prefix(300))

  @Test func aRowThatWorksIsTallerThanADoneOneAndKeepsItsHeightWhateverItDoes() async throws {
    let window = PeekWindow(tiles: [Self.tile])
    defer { window.close() }

    try await window.show(Self.peek([Self.row("reducer", badge: .done)]))
    let done = try #require(window.region)
    try await window.update(Self.peek([Self.row("reducer", .known(description: "Reading"))])) {
      $0.region?.height == done.height + ThemeSizes.tallRow - ThemeSizes.row
    }
    let working = try #require(window.region)
    let reported = window.regions.count

    for activity in [ActivityLine.unknown, .known(description: Self.longActivity)] {
      try await window.update(Self.peek([Self.row("reducer", activity)])) { shown in
        shown.surface.contentView?.layoutSubtreeIfNeeded()
        return shown.isPeeking
      }
    }
    try await window.update(
      Self.peek([
        Self.row("reducer", .known(description: Self.longActivity)),
        Self.row("notes", badge: .done),
      ])
    ) {
      $0.region?.height == working.height + ThemeSpacing.listRow + ThemeSizes.row
    }
    let afterwards = window.regions.dropFirst(reported).compactMap { $0?.frame }

    #expect(working.height == done.height + ThemeSizes.tallRow - ThemeSizes.row)
    #expect(working.width == done.width)
    #expect(afterwards.allSatisfy { $0.width == ThemeSizes.panelWidth })
    #expect(
      afterwards.allSatisfy {
        $0.height == working.height
          || $0.height == working.height + ThemeSpacing.listRow + ThemeSizes.row
      })
  }

  @Test func theRowIsAsTallWithAShortALongOrNoKnownActivityAndOneLineDoneOrFailed() {
    let heights = [
      ActivityLine.known(description: "Reading the reducer"),
      .known(description: Self.longActivity),
      .unknown,
    ].map { height(of: Self.row("reducer", $0)) }

    #expect(heights == Array(repeating: ThemeSizes.tallRow, count: 3))
    #expect(height(of: Self.row("reducer", badge: .done)) == ThemeSizes.row)
    #expect(height(of: Self.row("reducer", badge: .failed)) == ThemeSizes.row)
  }

  @Test func aClickAtTheTopOrTheBottomOfATallRowOpensIt() async throws {
    let window = PeekWindow(tiles: [Self.tile])
    defer { window.close() }

    try await window.show(Self.peek([Self.row("reducer", .known(description: "Reading"))]))
    let region = try #require(window.region)
    let bottom =
      region.maxY
      - (ThemeSpacing.footerTop + ThemeSizes.keycap + ThemeSpacing.footerBottom
        + ThemeSpacing.listVertical)
    let edges = [bottom - ThemeSizes.tallRow + 1, bottom - 1]

    for (index, edge) in edges.enumerated() {
      try await Eventually.click(
        in: window.surface, within: { window.region },
        along: { _ in [CGPoint(x: window.canvas.midX, y: edge)] },
        until: { window.sent.filter(Self.opensASession).count > index }
      )
    }

    #expect(
      window.sent.filter(Self.opensASession)
        == Array(repeating: .openSession(sessionIdentifier: "reducer"), count: 2))
  }

  @Test func withTwelveRowsThatWorkTheListScrollsToTheLastAndAClickThereOpensIt() async throws {
    let window = PeekWindow(tiles: [Self.tile])
    defer { window.close() }
    let rows = (1...12).map { number in
      SessionRow(
        identifier: "session\(number)",
        title: "Session \(number)",
        branch: nil,
        badge: nil,
        reason: nil,
        activity: .known(description: "Reading file \(number)"),
        sinceEpochMilliseconds: 0,
        progress: nil,
        subagents: nil,
        stages: [],
        stage: nil,
        isSelected: number == 12
      )
    }

    try await window.show(Self.peek(rows))
    let region = try #require(window.region)
    try await Eventually.click(
      in: window.surface, within: { window.region },
      along: { region in
        [
          CGPoint(
            x: window.canvas.midX,
            y: region.maxY
              - (ThemeSpacing.footerTop + ThemeSizes.keycap + ThemeSpacing.footerBottom
                + ThemeSpacing.listVertical + ThemeSizes.tallRow / 2))
        ]
      },
      until: { window.sent.contains(where: Self.opensASession) }
    )

    #expect(region.height < ThemeSizes.tallRow * 12)
    #expect(
      window.sent.first(where: Self.opensASession) == .openSession(sessionIdentifier: "session12"))
  }

  @Test func voiceOverSaysWhatTheSessionDoesOnceAndNothingWhenItIsNotKnown() {
    let known = SpokenSelection.sentence(of: Self.row("reducer", .known(description: "Reading")))
    let unknown = SpokenSelection.sentence(of: Self.row("reducer", .unknown))

    #expect(known == "Refactor the reducer. Working. Reading")
    #expect(unknown == "Refactor the reducer. Working")
  }

  private func height(of row: SessionRow) -> CGFloat {
    let hosting = NSHostingView(
      rootView: SessionRowView(row: row, accent: .bloom) {}
        .frame(width: ThemeSizes.panelWidth)
    )
    hosting.layoutSubtreeIfNeeded()
    return hosting.fittingSize.height
  }

  private static func opensASession(_ intent: Intent) -> Bool {
    if case .openSession = intent { return true }
    return false
  }

  private static func row(_ identifier: String, _ activity: ActivityLine) -> SessionRow {
    SessionRow(
      identifier: identifier,
      title: "Refactor the reducer",
      branch: "main",
      badge: nil,
      reason: nil,
      activity: activity,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [],
      stage: nil,
      isSelected: false
    )
  }

  private static func row(_ identifier: String, badge: Badge) -> SessionRow {
    SessionRow(
      identifier: identifier,
      title: "Refactor the reducer",
      branch: "main",
      badge: badge,
      reason: nil,
      sinceEpochMilliseconds: 0,
      progress: nil,
      subagents: nil,
      stages: [],
      stage: nil,
      isSelected: false
    )
  }

  private static func peek(_ rows: [SessionRow]) -> Peek {
    Peek(
      listing: .agents(groups: [
        PeekGroup(
          agent: tile,
          sessionCount: UInt32(rows.count),
          entries: rows.map { .session(row: $0) },
          limits: []
        )
      ]),
      sessionCount: UInt32(rows.count),
      renaming: nil,
      hasOpenedByItself: false
    )
  }
}
