import AppKit

@MainActor
public final class ScreenChanges {
  private static let settlingDelay: Duration = .milliseconds(100)

  private let onSettled: () -> Void
  private var observation: Task<Void, Never>?
  private var pendingSettle: Task<Void, Never>?

  public init(notificationCenter: NotificationCenter, onSettled: @escaping () -> Void) {
    self.onSettled = onSettled
    let changes = notificationCenter.notifications(
      named: NSApplication.didChangeScreenParametersNotification
    ).map { @Sendable _ in }
    observation = Task { [weak self] in
      for await _ in changes {
        self?.changed()
      }
    }
  }

  deinit {
    observation?.cancel()
    pendingSettle?.cancel()
  }

  private func changed() {
    pendingSettle?.cancel()
    pendingSettle = Task { [weak self] in
      try? await Task.sleep(for: Self.settlingDelay)
      guard !Task.isCancelled else { return }
      self?.onSettled()
    }
  }
}
