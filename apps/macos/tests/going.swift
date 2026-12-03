import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct GoingToTheTerminalTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 60, blue: 60),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test(arguments: [true, false])
  func theControlOfTheDetailGoesToTheTerminalOnlyWhenTheCoreSaysItCan(canJump: Bool)
    async throws
  {
    var sent: [Intent] = []
    var regions: [CGRect?] = []
    let model = NotchModel(
      isArmed: { _ in true },
      canAnswer: { _ in true },
      canBeChosen: { _ in true },
      send: { sent.append($0) },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    model.notchSize = CGSize(width: 185, height: 32)
    let window = NSWindow(
      contentRect: canvas, styleMask: [.borderless], backing: .buffered, defer: false)
    window.contentView = NSHostingView(
      rootView: ShellView(model: model) { region in
        regions.append(region?.frame)
      } onToastRegionChange: { _ in
      }
    )
    window.orderBack(nil)
    defer { window.orderOut(nil) }

    model.show(snapshot(in: .idle))
    try await Task.sleep(for: .milliseconds(300))
    model.show(snapshot(in: .panel(panel: .detail(detail: detail(canJump: canJump)))))
    try await Task.sleep(for: .milliseconds(900))

    let reported: CGRect? = regions.last ?? nil
    let region = try #require(reported)
    let control = CGPoint(
      x: region.maxX - ThemeSpacing.panelEdge - 6,
      y: canvas.height - region.maxY + ThemeSpacing.panelEdge + 4)
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      window.sendEvent(try #require(click(type, at: control, in: window)))
    }
    try await Task.sleep(for: .milliseconds(100))

    #expect(sent.contains(.jumpToTerminal(sessionIdentifier: "aurora-session")) == canJump)
    #expect(sent.count == 1)
  }

  private func detail(canJump: Bool) -> SessionDetail {
    SessionDetail(
      agent: Self.tile,
      row: SessionRow(
        identifier: "aurora-session",
        title: "Refactor the reducer",
        branch: nil,
        badge: nil,
        reason: nil,
        sinceEpochMilliseconds: 0,
        progress: nil,
        subagents: nil,
        stages: [],
        stage: nil,
        isSelected: false
      ),
      canBeDismissed: false,
      webAddress: nil,
      canJumpToTerminal: canJump,
      context: [],
      steps: [],
      output: [],
      limits: []
    )
  }

  private func click(_ type: NSEvent.EventType, at location: CGPoint, in window: NSWindow)
    -> NSEvent?
  {
    NSEvent.mouseEvent(
      with: type,
      location: location,
      modifierFlags: [],
      timestamp: ProcessInfo.processInfo.systemUptime,
      windowNumber: window.windowNumber,
      context: nil,
      eventNumber: 0,
      clickCount: 1,
      pressure: 1
    )
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: nil),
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
        showsWhatRequestsWouldDo: true,
        peekGrouping: .agent
      ),
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
