import AppKit

@MainActor
public final class ScreenChanges {
  private let settlingDelay: Duration
  private let onSettled: () -> Void
  private var observation: Task<Void, Never>?
  private var pendingSettle: Task<Void, Never>?

  public init(
    notificationCenter: NotificationCenter,
    settlingDelay: Duration = .milliseconds(100),
    onSettled: @escaping () -> Void
  ) {
    self.settlingDelay = settlingDelay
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
    pendingSettle = Task { [weak self, settlingDelay] in
      try? await Task.sleep(for: settlingDelay)
      guard !Task.isCancelled else { return }
      self?.onSettled()
    }
  }
}
