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
  private static let peek = Peek(
    listing: .agents(groups: [
      PeekGroup(agent: tile, sessionCount: 1, entries: [.session(row: row)], limits: [])
    ]),
    sessionCount: 1,
    renaming: nil,
    hasOpenedByItself: false)
  private static let longActivity = "Running the tests of the whole application"
  private static let notch = CGSize(width: 185, height: 32)
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func theRegionOfPeekReachesItsLastRowAndAClickThereOpensIt() async throws {
    var opened: [Intent] = []
    var regions: [CGRect?] = []
    let model = Self.model { opened.append($0) }
    let window = mounted(model) { regions.append($0) }
    defer { window.orderOut(nil) }

    model.show(snapshot(in: .idle))
    try await Eventually.wait { (regions.last ?? nil) != nil }
    model.show(snapshot(in: .panel(panel: .peek(peek: Self.peek))))
    try await Eventually.wait { (regions.last ?? nil)?.width == ThemeSizes.panelWidth }

    try await Eventually.click(
      in: window, within: { regions.last ?? nil },
      along: { region in
        [
          CGPoint(
            x: canvas.midX,
            y: region.maxY
              - (ThemeSpacing.footerTop + ThemeSizes.keycap + ThemeSpacing.footerBottom
                + ThemeSpacing.listVertical + ThemeSizes.row / 2))
        ]
      },
      until: { !opened.isEmpty }
    )
    let reported: CGRect? = regions.last ?? nil
    let region = try #require(reported)

    #expect(region.height > model.notchSize.height * 3)
    #expect(opened.count == 1)
  }

  @Test func eachSideOfLiveIsAsWideAsWhatItHoldsAndTheNotchStaysInTheMiddle() async throws {
    var regions: [CGRect?] = []
    let model = Self.model()
    let window = mounted(model) { regions.append($0) }
    defer { window.orderOut(nil) }
    let tileSide = ThemeSpacing.earTrailing + ThemeSizes.tile + ThemeSpacing.earLeading
    let stackSide = tileSide + ThemeSpacing.earItem + width(of: "+1", in: ThemeTypography.label)
    let timeSide =
      ThemeSpacing.earLeading + width(of: ElapsedView.widestBeforeAnHour)
      + ThemeSpacing.earItem + ThemeSizes.badge + ThemeSpacing.earTrailing

    model.show(snapshot(in: .live(session: live(saying: Self.longActivity))))
    try await Eventually.wait {
      sides(of: regions.last ?? nil).map { abs($0.leading - tileSide) < 1 } ?? false
    }
    let alone = try #require(sides(of: regions.last ?? nil))

    model.show(snapshot(in: .live(session: live(saying: Self.longActivity, othersWorking: 1))))
    try await Eventually.wait {
      sides(of: regions.last ?? nil).map { abs($0.leading - stackSide) < 1 } ?? false
    }
    let beside = try #require(sides(of: regions.last ?? nil))

    #expect(abs(alone.trailing - timeSide) < 1)
    #expect(abs(beside.trailing - timeSide) < 1)
    #expect(beside.leading > beside.trailing)
    #expect(timeSide <= model.liveSideLimit)
  }

  @Test func theTimeOfLiveKeepsItsWidthFromTheFirstSecondToTheLastBeforeAnHour() async throws {
    var regions: [CGRect?] = []
    let model = Self.model()
    let window = mounted(model) { regions.append($0) }
    defer { window.orderOut(nil) }

    model.show(snapshot(in: .live(session: live(saying: nil, workedFor: 5))))
    try await Eventually.wait { (regions.last ?? nil) != nil }
    let fresh = try #require(sides(of: regions.last ?? nil))
    model.show(snapshot(in: .live(session: live(saying: nil, workedFor: 7_200))))
    try await Eventually.wait { (sides(of: regions.last ?? nil)?.trailing ?? 0) > fresh.trailing }
    model.show(snapshot(in: .live(session: live(saying: nil, workedFor: 900))))
    try await Eventually.wait {
      (sides(of: regions.last ?? nil)?.trailing ?? .infinity) <= fresh.trailing
    }
    let later = try #require(sides(of: regions.last ?? nil))

    #expect(later.trailing == fresh.trailing)
    #expect(later.leading == fresh.leading)
  }

  @Test func liveSaysWhatTheSessionDoesOnlyToVoiceOverAndPeekShowsItsName() async throws {
    var regions: [CGRect?] = []
    let model = Self.model()
    let window = mounted(model) { regions.append($0) }
    defer { window.orderOut(nil) }
    let name = try #require(Self.row.title)

    model.show(snapshot(in: .live(session: live(saying: name))))
    try await Eventually.wait { spoken(in: window).values.contains(name) }
    let live = spoken(in: window)
    model.show(snapshot(in: .panel(panel: .peek(peek: Self.peek))))
    try await Eventually.wait { spoken(in: window).labels.contains { $0.contains(name) } }

    #expect(!live.labels.contains { $0.contains(name) })
    #expect(live.labels.contains { $0.contains(Self.tile.displayName) })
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

  private static func model(send: @escaping (Intent) -> Void = { _ in }) -> NotchModel {
    let model = NotchModel(
      isArmed: { _ in false },
      canAnswer: { _ in false },
      canBeChosen: { _ in false },
      send: send,
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    model.notchSize = notch
    model.notchSideSpace = 660
    return model
  }

  private func mounted(_ model: NotchModel, reporting: @escaping (CGRect?) -> Void) -> NSWindow {
    let window = NSWindow(
      contentRect: canvas, styleMask: [.borderless], backing: .buffered, defer: false)
    window.contentView = NSHostingView(
      rootView: ShellView(model: model) { region in
        reporting(region?.frame)
      } onToastRegionChange: { _ in
      }
    )
    window.orderBack(nil)
    return window
  }

  private func live(
    saying activity: String?, othersWorking: UInt32 = 0, workedFor seconds: TimeInterval = 0
  ) -> LiveSession {
    LiveSession(
      agent: Self.tile,
      spokenActivity: activity,
      progress: nil,
      sinceEpochMilliseconds: UInt64((Date.now.timeIntervalSince1970 - seconds) * 1_000),
      stage: nil,
      othersWorking: othersWorking
    )
  }

  private func sides(of region: CGRect?) -> (leading: CGFloat, trailing: CGFloat)? {
    region.map {
      (
        leading: canvas.midX - Self.notch.width / 2 - $0.minX,
        trailing: $0.maxX - canvas.midX - Self.notch.width / 2
      )
    }
  }

  private func width(of text: String, in font: Font = ThemeTypography.liveMeasure) -> CGFloat {
    NSHostingView(rootView: Text(verbatim: text).font(font).fixedSize()).fittingSize.width
  }

  private func spoken(in window: NSWindow) -> (labels: [String], values: [String]) {
    var labels: [String] = []
    var values: [String] = []
    var elements: [Any] = window.contentView.map { [$0] } ?? []
    while let element = elements.popLast() {
      guard let element = element as? NSAccessibilityProtocol else { continue }
      if let label = element.accessibilityLabel?(), !label.isEmpty {
        labels.append(label)
      }
      if let value = element.accessibilityValue?() as? String, !value.isEmpty {
        values.append(value)
      }
      elements.append(contentsOf: element.accessibilityChildren?() ?? [])
    }
    return (labels, values)
  }
}
