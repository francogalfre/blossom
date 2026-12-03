import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct AlertWindowTests {
  private static let tile = PluginTile(displayName: "Focus", initials: "F", logo: nil)
  private let canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)

  @Test func theToastOfAPluginIsDrawnTakesNoClickOrKeyAndLeavesAfterItsTime() async throws {
    var sent: [Intent] = []
    var reported: [Signal] = []
    var regions: [CGRect?] = []
    var toastRegions: [CGRect?] = []
    let model = NotchModel(
      isArmed: { _ in true },
      canAnswer: { _ in true },
      canBeChosen: { _ in true },
      send: { sent.append($0) },
      report: { reported.append($0) },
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
      } onToastRegionChange: { region in
        toastRegions.append(region)
      }
    )
    window.orderBack(nil)
    defer { window.orderOut(nil) }
    let toast = Toast(
      identifier: 3,
      arrival: 3,
      holdMilliseconds: 1500,
      isHeld: false,
      content: .alert(
        pluginIdentifier: "focus", tile: Self.tile, title: "Focus is over",
        detail: "Take 5 minutes.")
    )

    model.show(snapshot(in: .idle))
    try await Task.sleep(for: .milliseconds(300))
    model.show(snapshot(in: .toast(toast: toast)))
    try await Task.sleep(for: .milliseconds(700))

    let drawn: CGRect? = toastRegions.last ?? nil
    let region = try #require(drawn)
    #expect(region.width == ThemeSizes.toastWidth)
    #expect(region.height > model.notchSize.height * 2)
    #expect((regions.last ?? nil) == nil)
    let contentView = try #require(window.contentView)
    let bitmap = try #require(contentView.bitmapImageRepForCachingDisplay(in: contentView.bounds))
    contentView.cacheDisplay(in: contentView.bounds, to: bitmap)
    #expect(hasLetters(in: region.insetBy(dx: 0, dy: model.notchSize.height), of: bitmap))

    let inside = CGPoint(x: region.midX, y: canvas.height - region.midY)
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      window.sendEvent(try #require(click(type, at: inside, in: window)))
    }
    window.sendEvent(try #require(press(kReturn: "\r", in: window)))
    try await Task.sleep(for: .milliseconds(1500))

    #expect(sent.isEmpty)
    #expect(!window.isKeyWindow)
    #expect(reported.contains(.toastElapsed(toastIdentifier: 3)))
  }

  @Test func anEntryOfTheCatalogThatAsksForAlertsSaysSoBeforeItIsAdded() {
    let model = SettingsModel(
      version: "0.1.0",
      send: { _ in },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
    let heights = [false, true].map { asksForAlerts in
      let entry = CatalogPlugin(
        identifier: "focus",
        tile: Self.tile,
        version: "0.2.0",
        description: "A pomodoro timer.",
        network: ["api.example.com"],
        sends: [],
        tokens: [],
        sendsWithToken: [],
        files: [],
        folders: [],
        settings: [],
        hidden: [],
        asksForAlerts: asksForAlerts,
        hasIndicator: true,
        commands: [],
        hasPanel: false,
        hasPassed: true,
        size: 2048,
        readme: "https://github.com/galfrevn/blossom/blob/main/plugins/focus/README.md",
        standing: .available
      )
      let view = NSHostingView(
        rootView: CatalogEntryView(model: model, entry: entry, isAdding: false, isBusy: false)
          .frame(width: 520)
      )
      return view.fittingSize.height
    }

    #expect(heights[1] > heights[0] + ThemeSpacing.pluginPermission)
  }

  @Test func theSwitchOfAlertsGrantsThemAndThenRevokesThem() async throws {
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
    let alerts = PluginPermission(capability: .alerts, asked: [], granted: [])
    let focus = Plugin(
      identifier: "focus",
      isEnabled: true,
      status: .loaded(
        description: PluginDescription(
          tile: Self.tile,
          contributions: Contributions(hasIndicator: true, commands: [], hasPanel: false))),
      indicator: nil,
      unavailability: nil,
      permissions: [alerts]
    )
    model.show([focus], rejection: nil)
    let size = CGSize(width: 520, height: 160)
    let window = NSWindow(
      contentRect: CGRect(origin: .zero, size: size), styleMask: [.borderless],
      backing: .buffered, defer: false)
    window.contentView = NSHostingView(
      rootView: PluginRowView(model: model, plugin: focus)
        .frame(width: size.width, height: size.height, alignment: .top)
    )
    window.orderBack(nil)
    defer { window.orderOut(nil) }
    try await Task.sleep(for: .milliseconds(300))

    #expect(!model.isGranted(alerts, of: focus))
    let column = size.width - ThemeSpacing.rowEdge - ThemeSizes.switchTrack.width / 2
    var height: CGFloat = 0
    while height < size.height && sent.isEmpty {
      for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
        window.sendEvent(try #require(click(type, at: CGPoint(x: column, y: height), in: window)))
      }
      try await Task.sleep(for: .milliseconds(20))
      if sent.isEmpty {
        height += 4
      }
    }
    #expect(sent == [.managePlugin(intent: .grant(pluginIdentifier: "focus", capability: .alerts))])
    #expect(model.isGranted(alerts, of: focus))

    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      window.sendEvent(try #require(click(type, at: CGPoint(x: column, y: height), in: window)))
    }
    try await Task.sleep(for: .milliseconds(100))

    #expect(
      sent.last == .managePlugin(intent: .revoke(pluginIdentifier: "focus", capability: .alerts)))
    #expect(!model.isGranted(alerts, of: focus))
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [], overflowCount: 0, badge: nil),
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

  private func press(kReturn key: String, in window: NSWindow) -> NSEvent? {
    NSEvent.keyEvent(
      with: .keyDown,
      location: .zero,
      modifierFlags: [],
      timestamp: ProcessInfo.processInfo.systemUptime,
      windowNumber: window.windowNumber,
      context: nil,
      characters: key,
      charactersIgnoringModifiers: key,
      isARepeat: false,
      keyCode: 36
    )
  }

  private func hasLetters(in region: CGRect, of bitmap: NSBitmapImageRep) -> Bool {
    let scale = CGFloat(bitmap.pixelsWide) / canvas.width
    let columns = Int(region.minX * scale)..<Int(region.maxX * scale)
    let rows = Int(region.minY * scale)..<Int(region.maxY * scale)
    return rows.contains { row in
      columns.contains { column in
        guard let color = bitmap.colorAt(x: column, y: row)?.usingColorSpace(.deviceRGB) else {
          return false
        }
        return color.brightnessComponent > 0.6 && color.alphaComponent > 0.5
      }
    }
  }
}
