import AppKit

@MainActor
public final class ShortcutRecorder {
  public var onOutcome: (ShortcutOutcome) -> Void = { _ in }
  private var keyMonitor: Any?
  private var resignationObserver: (any NSObjectProtocol)?

  public init() {}

  public var isRecording: Bool {
    keyMonitor != nil
  }

  public func start(in window: NSWindow) {
    guard keyMonitor == nil else { return }
    let reserved = ReservedShortcut.bySystem()
    keyMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) {
      [weak self, weak window] event in
      guard event.window === window else { return event }
      let outcome = ShortcutOutcome(
        keyCode: event.keyCode,
        characters: event.charactersIgnoringModifiers ?? "",
        modifiers: event.modifierFlags,
        reserved: reserved
      )
      if let outcome {
        self?.finish(with: outcome)
      }
      return nil
    }
    resignationObserver = NotificationCenter.default.addObserver(
      forName: NSWindow.didResignKeyNotification,
      object: window,
      queue: .main
    ) { [weak self] _ in
      MainActor.assumeIsolated {
        self?.cancel()
      }
    }
  }

  public func cancel() {
    guard keyMonitor != nil else { return }
    finish(with: .cancelled)
  }

  private func finish(with outcome: ShortcutOutcome) {
    keyMonitor.map(NSEvent.removeMonitor)
    resignationObserver.map(NotificationCenter.default.removeObserver)
    keyMonitor = nil
    resignationObserver = nil
    onOutcome(outcome)
  }
}
