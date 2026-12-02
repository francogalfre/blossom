import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct ProjectTests {
  fileprivate static let tile = Tile(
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
    let window = ShownPeek(canvas: canvas)
    defer { window.close() }

    try await window.show(Self.peek(isOpen: false))
    let region = try #require(window.region)
    window.click(at: canvas.height - region.minY - region.height * 0.55)
    try await Task.sleep(for: .milliseconds(100))

    #expect(window.sent == [.toggleProject(project: Self.project)])
  }

  @Test func anOpenProjectGrowsTheRegionToItsLastRowAndAClickThereOpensIt() async throws {
    let window = ShownPeek(canvas: canvas)
    defer { window.close() }

    try await window.show(Self.peek(isOpen: false))
    let closed = try #require(window.region)
    try await window.show(Self.peek(isOpen: true))
    let open = try #require(window.region)

    var depth = open.maxY - 1
    while depth > open.minY, !window.sent.contains(where: { Self.opensASession($0) }) {
      window.click(at: canvas.height - depth)
      try await Task.sleep(for: .milliseconds(20))
      depth -= 4
    }

    #expect(open.height > closed.height + ThemeSizes.tallRow * 2)
    #expect(open.contains(CGPoint(x: canvas.midX, y: depth)))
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
      groups: [
        PeekGroup(agent: tile, sessionCount: 3, entries: [.project(project: project)], limits: [])
      ],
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

@MainActor
private final class ShownPeek {
  private(set) var sent: [Intent] = []
  private var regions: [CGRect?] = []
  private let window: NSWindow
  private let canvas: CGRect
  private lazy var model = NotchModel(
    isArmed: { _ in false },
    canAnswer: { _ in false },
    canBeChosen: { _ in false },
    send: { [unowned self] in sent.append($0) },
    report: { _ in },
    play: { _ in },
    showSettings: {},
    bringOwnAgent: {},
    useAnotherShortcut: {},
    terminate: {}
  )

  init(canvas: CGRect) {
    self.canvas = canvas
    window = NSWindow(
      contentRect: canvas, styleMask: [.borderless], backing: .buffered, defer: false)
    model.notchSize = CGSize(width: 185, height: 32)
    window.contentView = NSHostingView(
      rootView: ShellView(model: model) { [unowned self] region in
        regions.append(region?.frame)
      } onToastRegionChange: { _ in
      }
    )
    window.orderBack(nil)
    model.show(ShownPeek.snapshot(in: .idle))
  }

  var region: CGRect? {
    regions.last ?? nil
  }

  func show(_ peek: Peek) async throws {
    try await Task.sleep(for: .milliseconds(300))
    model.show(Self.snapshot(in: .panel(panel: .peek(peek: peek))))
    try await Task.sleep(for: .milliseconds(900))
  }

  func click(at height: CGFloat) {
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      let press = NSEvent.mouseEvent(
        with: type,
        location: CGPoint(x: canvas.midX, y: height),
        modifierFlags: [],
        timestamp: ProcessInfo.processInfo.systemUptime,
        windowNumber: window.windowNumber,
        context: nil,
        eventNumber: 0,
        clickCount: 1,
        pressure: 1
      )
      if let press {
        window.sendEvent(press)
      }
    }
  }

  func close() {
    window.orderOut(nil)
  }

  private static func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [ProjectTests.tile], overflowCount: 0, badge: nil),
      cue: nil,
      tap: nil,
      preferences: Preferences(
        opensAtLogin: false,
        screen: .builtIn,
        hidesInFullScreen: false,
        countsAppsThatFillTheScreen: false,
        hidesUntilNeeded: false,
        scheme: .system,
        accent: .bloom,
        playsNeedsYouSound: false,
        playsFailedSound: false,
        playsDoneSound: false,
        playsHaptics: false,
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
        showsWhatRequestsWouldDo: true
      ),
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
