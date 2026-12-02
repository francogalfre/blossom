import AppKit
import Bridge
import SwiftUI

@testable import Presentation

@MainActor
final class PeekWindow {
  private(set) var sent: [Intent] = []
  private(set) var regions: [InteractiveRegion?] = []
  let canvas: CGRect
  private let window: TypingWindow
  private let tiles: [Tile]
  private(set) lazy var model = NotchModel(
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

  init(tiles: [Tile]) {
    self.tiles = tiles
    canvas = CGRect(origin: .zero, size: ThemeSizes.canvas)
    window = TypingWindow(
      contentRect: canvas, styleMask: [.borderless], backing: .buffered, defer: false)
    model.notchSize = CGSize(width: 185, height: 32)
    window.contentView = NSHostingView(
      rootView: ShellView(model: model) { [unowned self] region in
        regions.append(region)
      } onToastRegionChange: { _ in
      }
    )
    window.orderBack(nil)
    model.show(snapshot(in: .idle))
  }

  var region: CGRect? {
    regions.last??.frame
  }

  var firstResponder: NSResponder? {
    window.firstResponder
  }

  func show(_ peek: Peek) async throws {
    try await Task.sleep(for: .milliseconds(300))
    try await update(peek)
  }

  func update(_ peek: Peek) async throws {
    model.show(snapshot(in: .panel(panel: .peek(peek: peek))))
    try await Task.sleep(for: .milliseconds(900))
  }

  func click(atHeight height: CGFloat) {
    click(at: CGPoint(x: canvas.midX, y: height))
  }

  func click(at point: CGPoint) {
    for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
      let press = NSEvent.mouseEvent(
        with: type,
        location: point,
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

  func type(_ characters: String, keyCode: UInt16 = 0) {
    let key = NSEvent.keyEvent(
      with: .keyDown,
      location: .zero,
      modifierFlags: [],
      timestamp: ProcessInfo.processInfo.systemUptime,
      windowNumber: window.windowNumber,
      context: nil,
      characters: characters,
      charactersIgnoringModifiers: characters,
      isARepeat: false,
      keyCode: keyCode
    )
    if let key {
      window.sendEvent(key)
    }
  }

  func close() {
    window.orderOut(nil)
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: tiles, overflowCount: 0, badge: nil),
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

private final class TypingWindow: NSWindow {
  override var canBecomeKey: Bool { true }
}
