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

  var surface: NSWindow {
    window
  }

  func show(_ peek: Peek, until isReady: (PeekWindow) -> Bool = \.isPeeking) async throws {
    try await Eventually.wait { region != nil }
    try await update(peek, until: isReady)
  }

  func update(_ peek: Peek, until isReady: (PeekWindow) -> Bool = \.isPeeking) async throws {
    model.show(snapshot(in: .panel(panel: .peek(peek: peek))))
    try await Eventually.wait { isReady(self) }
  }

  var isPeeking: Bool {
    region?.width == ThemeSizes.panelWidth
  }

  var isRenaming: Bool {
    firstResponder is NSTextView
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
        showsWhatSessionsChanged: true,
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
