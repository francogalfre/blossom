import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct ReachTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 60, blue: 60),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let row = SessionRow(
    identifier: "row",
    title: "Refactor the reducer",
    branch: nil,
    badge: .done,
    reason: nil,
    sinceEpochMilliseconds: 0,
    progress: nil,
    subagents: nil,
    stages: [],
    stage: nil,
    isSelected: false
  )
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func theRegionOfPeekReachesItsLastRowAndAClickThereOpensIt() async throws {
    var opened: [Intent] = []
    var regions: [CGRect?] = []
    let model = NotchModel(
      isArmed: { _ in false },
      canAnswer: { _ in false },
      canBeChosen: { _ in false },
      send: { opened.append($0) },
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
    let peek = Peek(
      listing: .agents(groups: [
        PeekGroup(agent: Self.tile, sessionCount: 1, entries: [.session(row: Self.row)], limits: [])
      ]),
      sessionCount: 1,
      renaming: nil,
      hasOpenedByItself: false)

    model.show(snapshot(in: .idle))
    try await Task.sleep(for: .milliseconds(300))
    model.show(snapshot(in: .panel(panel: .peek(peek: peek))))
    try await Task.sleep(for: .milliseconds(900))

    let reported: CGRect? = regions.last ?? nil
    let region = try #require(reported)
    let lastRow =
      region.maxY
      - (ThemeSpacing.footerTop + ThemeSizes.keycap + ThemeSpacing.footerBottom
        + ThemeSpacing.listVertical + ThemeSizes.row / 2)
    let rowDepth = canvas.height - lastRow
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      let press = try #require(
        NSEvent.mouseEvent(
          with: type,
          location: CGPoint(x: canvas.midX, y: rowDepth),
          modifierFlags: [],
          timestamp: ProcessInfo.processInfo.systemUptime,
          windowNumber: window.windowNumber,
          context: nil,
          eventNumber: 0,
          clickCount: 1,
          pressure: 1
        )
      )
      window.sendEvent(press)
    }
    try await Task.sleep(for: .milliseconds(100))

    #expect(region.height > model.notchSize.height * 3)
    #expect(opened.count == 1)
  }

  @Test func eachSideOfLiveIsAsWideAsWhatItHoldsAndTheNotchStaysInTheMiddle() async throws {
    var regions: [CGRect?] = []
    let model = NotchModel(
      isArmed: { _ in false },
      canAnswer: { _ in false },
      canBeChosen: { _ in false },
      send: { _ in },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    let notch = CGSize(width: 185, height: 32)
    model.notchSize = notch
    model.notchSideSpace = 660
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
    let session = LiveSession(
      agent: Self.tile,
      activity: "Running the tests of the whole application",
      progress: nil,
      sinceEpochMilliseconds: 0,
      stage: nil,
      othersWorking: 0
    )

    model.show(snapshot(in: .live(session: session)))
    try await Task.sleep(for: .milliseconds(900))

    let reported: CGRect? = regions.last ?? nil
    let region = try #require(reported)
    let leading = canvas.midX - notch.width / 2 - region.minX
    let trailing = region.maxX - canvas.midX - notch.width / 2
    let tileSide = ThemeSpacing.earTrailing + ThemeSizes.tile + ThemeSpacing.earLeading

    #expect(abs(leading - tileSide) < 1)
    #expect(trailing > leading * 2)
    #expect(trailing <= model.liveSideLimit + 1)
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: .done),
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
