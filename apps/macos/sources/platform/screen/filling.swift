import AppKit

@MainActor
public final class ScreenFilling {
  private static let interval: Duration = .seconds(1)

  private let onChange: (Bool) -> Void
  private var isInFront = false
  private var polling: Task<Void, Never>?

  public init(onChange: @escaping (Bool) -> Void) {
    self.onChange = onChange
  }

  deinit {
    polling?.cancel()
  }

  var isPolling: Bool {
    polling != nil
  }

  public func follow(isCounted: Bool, canBeSeen: Bool) {
    if !isCounted {
      report(isInFront: false)
    }
    guard isCounted, canBeSeen else {
      polling?.cancel()
      polling = nil
      return
    }
    guard polling == nil else { return }
    polling = Task { [weak self] in
      while !Task.isCancelled {
        self?.report(isInFront: Self.isTheFrontmostApplicationFillingAScreen)
        try? await Task.sleep(for: Self.interval)
      }
    }
  }

  static func fillsAScreen(windowFrames: [CGRect], screenFrames: [CGRect]) -> Bool {
    windowFrames.contains { windowFrame in screenFrames.contains(windowFrame) }
  }

  private func report(isInFront: Bool) {
    guard isInFront != self.isInFront else { return }
    self.isInFront = isInFront
    onChange(isInFront)
  }

  private static var isTheFrontmostApplicationFillingAScreen: Bool {
    guard let frontmost = NSWorkspace.shared.frontmostApplication,
      frontmost != NSRunningApplication.current
    else { return false }
    let windows =
      CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
      as? [[String: Any]] ?? []
    let windowFrames = windows.compactMap { window -> CGRect? in
      guard window[kCGWindowOwnerPID as String] as? pid_t == frontmost.processIdentifier,
        window[kCGWindowLayer as String] as? Int == 0,
        let bounds = window[kCGWindowBounds as String] as? NSDictionary
      else { return nil }
      return CGRect(dictionaryRepresentation: bounds as CFDictionary)
    }
    let primaryHeight = NSScreen.screens.first?.frame.height ?? 0
    let screenFrames = NSScreen.screens.map { screen in
      CGRect(
        x: screen.frame.minX,
        y: primaryHeight - screen.frame.maxY,
        width: screen.frame.width,
        height: screen.frame.height
      )
    }
    return fillsAScreen(windowFrames: windowFrames, screenFrames: screenFrames)
  }
}
