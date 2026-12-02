import AppKit
import Bridge
import Testing

@testable import Presentation

@MainActor
struct GroupingTests {
  private static let aurora = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 85, blue: 61),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let borealis = Tile(
    identifier: "borealis",
    displayName: "Borealis",
    initials: "BO",
    background: TileColor(red: 242, green: 242, blue: 240),
    foreground: TileColor(red: 14, green: 14, blue: 16),
    logo: nil
  )

  @Test func aClickOnTheLastRowOfTheLastProjectOpensItsSession() async throws {
    let window = PeekWindow(tiles: [Self.aurora, Self.borealis])
    defer { window.close() }

    try await window.show(Self.peek(isApiOpen: true))
    let region = try #require(window.region)

    var depth = region.maxY - 1
    while depth > region.minY, !window.sent.contains(where: Self.opensASession) {
      window.click(atHeight: window.canvas.height - depth)
      try await Task.sleep(for: .milliseconds(20))
      depth -= 4
    }

    #expect(
      window.sent.first(where: Self.opensASession) == .openSession(sessionIdentifier: "notes"))
  }

  @Test func aClickOnAFoldedProjectAsksToOpenItAndItsRowsGrowTheRegion() async throws {
    let window = PeekWindow(tiles: [Self.aurora, Self.borealis])
    defer { window.close() }

    try await window.show(Self.peek(isApiOpen: false))
    let folded = try #require(window.region)
    var depth = folded.maxY - 1
    while depth > folded.minY, !window.sent.contains(where: Self.togglesAFold) {
      window.click(atHeight: window.canvas.height - depth)
      try await Task.sleep(for: .milliseconds(20))
      depth -= 4
    }
    #expect(window.sent.last == .toggleFoldedProject(name: .known(name: "api")))

    try await window.update(Self.peek(isApiOpen: true))
    let open = try #require(window.region)
    #expect(open.height >= folded.height + ThemeSizes.row)
  }

  @Test func aClickOnTheOtherGroupingAsksForIt() async throws {
    let window = PeekWindow(tiles: [Self.aurora, Self.borealis])
    defer { window.close() }

    try await window.show(Self.peek(isApiOpen: false))
    let region = try #require(window.region)
    let depth =
      region.minY + window.model.notchSize.height + ThemeSpacing.groupingTop
      + ThemeSizes.segmentedItem / 2 + ThemeSpacing.segmentedTrack
    var left = region.maxX - ThemeSpacing.panelEdge - ThemeSpacing.segmentedTrack - 1
    while left > region.midX, !window.sent.contains(where: Self.changesTheGrouping) {
      window.click(at: CGPoint(x: left, y: window.canvas.height - depth))
      try await Task.sleep(for: .milliseconds(20))
      left -= 6
    }
    let toProject = window.sent.first(where: Self.changesTheGrouping)
    #expect(toProject == .changePreference(change: .peekGrouping(peekGrouping: .agent)))
  }

  @Test func theGroupingKeyAsksForTheOtherGrouping() async throws {
    let window = PeekWindow(tiles: [Self.aurora, Self.borealis])
    defer { window.close() }

    try await window.show(Self.peek(isApiOpen: false))

    #expect(window.model.press(Self.keystroke("g")))
    #expect(window.sent.last == .changePreference(change: .peekGrouping(peekGrouping: .agent)))
  }

  @Test func aProjectSaysItsBranchItsCountAndWhenItWasDone() throws {
    let projects: [PeekProject]
    if case .projects(let listed, _) = Self.peek(isApiOpen: false).listing {
      projects = listed
    } else {
      projects = []
    }
    let api = try #require(projects.first { $0.name == .known(name: "api") })
    let aDayLater = Date(timeIntervalSince1970: 26 * 60 * 60)

    #expect(PeekProjectWords.count(of: projects[0]) == "main · 2")
    #expect(PeekProjectWords.name(of: projects[2]) == "No project")
    #expect(PeekProjectWords.folded(of: api, at: aDayLater).hasSuffix(", done yesterday"))
    #expect(
      PeekProjectWords.folded(of: api, at: Date(timeIntervalSince1970: 120))
        .hasSuffix(", done 2 min ago"))
    #expect(PeekProjectWords.spoken(of: api).hasSuffix("Closed"))
  }

  private static func opensASession(_ intent: Intent) -> Bool {
    if case .openSession = intent { return true }
    return false
  }

  private static func togglesAFold(_ intent: Intent) -> Bool {
    if case .toggleFoldedProject = intent { return true }
    return false
  }

  private static func changesTheGrouping(_ intent: Intent) -> Bool {
    if case .changePreference(.peekGrouping) = intent { return true }
    return false
  }

  static func keystroke(_ typed: String) -> Keystroke {
    Keystroke(
      typed: typed,
      latin: typed,
      digitPosition: nil,
      holdsShift: false,
      holdsAnotherModifier: false
    )
  }

  private static func peek(isApiOpen: Bool) -> Peek {
    let blossom = PeekProject(
      name: .known(name: "blossom"),
      branch: "main",
      sessionCount: 2,
      isFolded: false,
      isOpen: false,
      isSelected: false,
      finishedAtEpochMilliseconds: nil,
      members: [
        ProjectMember(agent: borealis, row: row("flaky", "Fix the flaky notch tests", .needsYou)),
        ProjectMember(agent: aurora, row: row("reducer", "Refactor the reducer", nil)),
      ]
    )
    let api = PeekProject(
      name: .known(name: "api"),
      branch: "main",
      sessionCount: 1,
      isFolded: true,
      isOpen: isApiOpen,
      isSelected: false,
      finishedAtEpochMilliseconds: 0,
      members: isApiOpen
        ? [ProjectMember(agent: aurora, row: row("archive", "Clean the old routes", .done))] : []
    )
    let loose = PeekProject(
      name: .unknown,
      branch: nil,
      sessionCount: 1,
      isFolded: false,
      isOpen: false,
      isSelected: false,
      finishedAtEpochMilliseconds: nil,
      members: [ProjectMember(agent: aurora, row: row("notes", "Sort the notes", nil))]
    )
    return Peek(
      listing: .projects(projects: [blossom, api, loose], limits: []),
      sessionCount: 4,
      renaming: nil,
      hasOpenedByItself: false
    )
  }

  static func row(_ identifier: String, _ title: String, _ badge: Badge?) -> SessionRow {
    SessionRow(
      identifier: identifier,
      title: title,
      branch: nil,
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
}
