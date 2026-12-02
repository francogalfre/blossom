import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct PlanLimitTests {
  private static let tile = Tile(
    identifier: "codex",
    displayName: "Codex",
    initials: "C",
    background: TileColor(red: 242, green: 242, blue: 240),
    foreground: TileColor(red: 0, green: 0, blue: 0),
    logo: nil
  )
  private static let row = SessionRow(
    identifier: "row",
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
  )
  private static let fiveHours = PlanLimit(
    usedPercent: 82, windowMinutes: 300, resetsAtSeconds: 1_796_131_800, isPastTheThreshold: true)
  private static let week = PlanLimit(
    usedPercent: 31, windowMinutes: 10_080, resetsAtSeconds: 1_796_428_800,
    isPastTheThreshold: false)
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func aWindowIsNamedByItsLengthAndSaysItsShare() {
    let named = [300, 10_080, 20_160, 1_440, 4_320, 90].map { minutes in
      PlanLimitPhrases.window(
        of: PlanLimit(
          usedPercent: 0, windowMinutes: UInt32(minutes), resetsAtSeconds: 0,
          isPastTheThreshold: false))
    }

    #expect(named == ["5 h", "week", "2 weeks", "day", "3 d", "90 min"])
    #expect(PlanLimitPhrases.share(of: Self.fiveHours) == "5 h 82%")
  }

  @Test func aResetIsSaidInTheWordsOfTheAppWhateverTheLanguageOfTheMac() {
    let now = Date(timeIntervalSince1970: 1_796_131_800 - 7_800)
    let reset = { (seconds: UInt64) in
      PlanLimitPhrases.reset(
        of: PlanLimit(
          usedPercent: 0, windowMinutes: 300, resetsAtSeconds: seconds, isPastTheThreshold: false),
        at: now)
    }

    #expect(reset(1_796_131_800) == "2 hr 10 min")
    #expect(reset(1_796_131_800 - 7_800 + 300_000) == "3 days")
    #expect(reset(1) == "0 sec")
  }

  @Test func theToastOfALimitSaysTheAgentTheShareAndTheWindow() {
    let toast = Toast(
      identifier: 3,
      arrival: 3,
      holdMilliseconds: 4000,
      isHeld: false,
      content: .limit(agent: Self.tile, limit: Self.fiveHours)
    )

    #expect(ToastMessageView.title(of: toast) == "Codex used 82% of its 5 h limit")
    #expect(ToastMessageView.line(of: toast).hasPrefix("It resets in "))
  }

  @Test func theLineOfLimitsGrowsPeekAndItsRegionAndTheLastRowStillOpens() async throws {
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

    model.show(snapshot(in: .idle))
    try await Task.sleep(for: .milliseconds(300))
    model.show(snapshot(in: .panel(panel: .peek(peek: Self.peek(limits: [])))))
    try await Task.sleep(for: .milliseconds(900))
    let reportedWithout: CGRect? = regions.last ?? nil
    let without = try #require(reportedWithout)
    model.show(
      snapshot(in: .panel(panel: .peek(peek: Self.peek(limits: [Self.fiveHours, Self.week])))))
    try await Task.sleep(for: .milliseconds(900))
    let reportedWith: CGRect? = regions.last ?? nil
    let with = try #require(reportedWith)
    let opens = Intent.openSession(sessionIdentifier: "row")

    var depth = with.maxY - 1
    while depth > with.minY, !opened.contains(opens) {
      for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
        let press = try #require(
          NSEvent.mouseEvent(
            with: type,
            location: CGPoint(x: canvas.midX, y: canvas.height - depth),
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
      try await Task.sleep(for: .milliseconds(20))
      depth -= 4
    }

    #expect(with.height > without.height)
    #expect(opened == [opens])
    #expect(with.contains(CGPoint(x: canvas.midX, y: depth)))
  }

  @Test func theRowsOfPlanLimitsSendTheirPreferences() async throws {
    var sent: [Intent] = []
    let model = SettingsModel(
      version: "0.1.0",
      send: { sent.append($0) },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
    let size = CGSize(width: 680, height: 1200)
    let window = NSWindow(
      contentRect: CGRect(origin: .zero, size: size), styleMask: [.borderless],
      backing: .buffered, defer: false)
    window.contentView = NSHostingView(
      rootView: GeneralPaneView(model: model, preferences: preferences())
        .frame(width: size.width, height: size.height))
    window.orderBack(nil)
    defer { window.orderOut(nil) }
    try await Task.sleep(for: .milliseconds(300))
    let allows = Intent.changePreference(
      change: .asksCommandLinesForLimits(asksCommandLinesForLimits: true))
    let warns = Intent.changePreference(change: .limitThreshold(limitThreshold: .ninetyFive))

    var height: CGFloat = 1
    while height < size.height, !(sent.contains(allows) && sent.contains(warns)) {
      for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
        let press = try #require(
          NSEvent.mouseEvent(
            with: type,
            location: CGPoint(
              x: size.width - ThemeSpacing.paneEdge - ThemeSpacing.rowEdge - 12, y: height),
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
      try await Task.sleep(for: .milliseconds(10))
      height += 4
    }

    #expect(sent.contains(allows))
    #expect(sent.contains(warns))
  }

  private static func peek(limits: [PlanLimit]) -> Peek {
    Peek(
      listing: .agents(groups: [
        PeekGroup(agent: tile, sessionCount: 1, entries: [.session(row: row)], limits: limits)
      ]),
      sessionCount: 1,
      renaming: nil,
      hasOpenedByItself: false)
  }

  private func preferences() -> Preferences {
    Preferences(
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
    )
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: nil),
      cue: nil,
      tap: nil,
      preferences: preferences(),
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
