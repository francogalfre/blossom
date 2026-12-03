import AppKit
import Testing

@testable import Platform

@MainActor
struct ScreenChangesTests {
  private let notificationCenter = NotificationCenter()

  @Test func severalChangesInARowSettleOnce() async throws {
    var settledCount = 0
    let changes = ScreenChanges(notificationCenter: notificationCenter, settlingDelay: .seconds(1))
    {
      settledCount += 1
    }

    for _ in 0..<5 {
      notificationCenter.post(
        name: NSApplication.didChangeScreenParametersNotification, object: nil)
      await Task.yield()
    }

    #expect(settledCount == 0)

    try await Eventually.wait { settledCount > 0 }

    #expect(settledCount == 1)
    withExtendedLifetime(changes) {}
  }

  @Test func changesApartSettleEachTime() async throws {
    var settledCount = 0
    let changes = ScreenChanges(notificationCenter: notificationCenter) {
      settledCount += 1
    }

    notificationCenter.post(name: NSApplication.didChangeScreenParametersNotification, object: nil)
    try await Eventually.wait { settledCount == 1 }
    notificationCenter.post(name: NSApplication.didChangeScreenParametersNotification, object: nil)
    try await Eventually.wait { settledCount == 2 }

    #expect(settledCount == 2)
    withExtendedLifetime(changes) {}
  }
}
