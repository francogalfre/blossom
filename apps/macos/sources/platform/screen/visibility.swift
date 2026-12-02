import AppKit

@MainActor
public final class ScreenVisibility {
  private static let screenLocked = Notification.Name("com.apple.screenIsLocked")
  private static let screenUnlocked = Notification.Name("com.apple.screenIsUnlocked")

  public private(set) var canBeSeen = true
  private let onChange: (Bool) -> Void
  private var isAwake = true
  private var areScreensAwake = true
  private var isSessionActive = true
  private var isUnlocked = true
  private var isWindowShown = true
  private var observations: [Task<Void, Never>] = []

  public init(
    workspaceCenter: NotificationCenter,
    distributedCenter: NotificationCenter,
    windowCenter: NotificationCenter,
    window: NSWindow,
    onChange: @escaping (Bool) -> Void
  ) {
    self.onChange = onChange
    observe(NSWorkspace.willSleepNotification, in: workspaceCenter) { $0.isAwake = false }
    observe(NSWorkspace.didWakeNotification, in: workspaceCenter) { $0.isAwake = true }
    observe(NSWorkspace.screensDidSleepNotification, in: workspaceCenter) {
      $0.areScreensAwake = false
    }
    observe(NSWorkspace.screensDidWakeNotification, in: workspaceCenter) {
      $0.areScreensAwake = true
    }
    observe(NSWorkspace.sessionDidResignActiveNotification, in: workspaceCenter) {
      $0.isSessionActive = false
    }
    observe(NSWorkspace.sessionDidBecomeActiveNotification, in: workspaceCenter) {
      $0.isSessionActive = true
    }
    observe(Self.screenLocked, in: distributedCenter) { $0.isUnlocked = false }
    observe(Self.screenUnlocked, in: distributedCenter) { $0.isUnlocked = true }
    observe(NSWindow.didChangeOcclusionStateNotification, in: windowCenter, of: window) {
      [weak window] visibility in
      visibility.isWindowShown = window?.occlusionState.contains(.visible) ?? false
    }
  }

  deinit {
    for observation in observations {
      observation.cancel()
    }
  }

  private func observe(
    _ name: Notification.Name,
    in center: NotificationCenter,
    of window: NSWindow? = nil,
    _ change: @escaping (ScreenVisibility) -> Void
  ) {
    let notifications = center.notifications(named: name, object: window).map { @Sendable _ in }
    observations.append(
      Task { [weak self] in
        for await _ in notifications {
          guard let self else { return }
          change(self)
          self.follow()
        }
      }
    )
  }

  private func follow() {
    let canBeSeen =
      isAwake && areScreensAwake && isSessionActive && isUnlocked && isWindowShown
    guard canBeSeen != self.canBeSeen else { return }
    self.canBeSeen = canBeSeen
    onChange(canBeSeen)
  }
}
