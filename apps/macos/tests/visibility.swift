import AppKit
import Testing

@testable import Platform

@MainActor
final class ScreenVisibilityTests {
  private let workspaceCenter = NotificationCenter()
  private let distributedCenter = NotificationCenter()
  private let windowCenter = NotificationCenter()
  private let window = NSWindow()
  private var changes: [Bool] = []
  private var visibility: ScreenVisibility?

  init() {
    visibility = ScreenVisibility(
      workspaceCenter: workspaceCenter,
      distributedCenter: distributedCenter,
      windowCenter: windowCenter,
      window: window
    ) { [weak self] canBeSeen in
      self?.changes.append(canBeSeen)
    }
  }

  @Test func itCanBeSeenUntilTheSystemSaysOtherwise() {
    #expect(visibility?.canBeSeen == true)
    #expect(changes.isEmpty)
  }

  @Test func screensThatSleepHideItUntilTheyWake() async {
    await post(NSWorkspace.screensDidSleepNotification, in: workspaceCenter)

    #expect(visibility?.canBeSeen == false)

    await post(NSWorkspace.screensDidWakeNotification, in: workspaceCenter)

    #expect(visibility?.canBeSeen == true)
    #expect(changes == [false, true])
  }

  @Test func aMacThatSleepsHidesItUntilItWakes() async {
    await post(NSWorkspace.willSleepNotification, in: workspaceCenter)
    await post(NSWorkspace.didWakeNotification, in: workspaceCenter)

    #expect(changes == [false, true])
  }

  @Test func aSessionThatIsNotActiveHidesItUntilItIsAgain() async {
    await post(NSWorkspace.sessionDidResignActiveNotification, in: workspaceCenter)
    await post(NSWorkspace.sessionDidBecomeActiveNotification, in: workspaceCenter)

    #expect(changes == [false, true])
  }

  @Test func screensThatWakeIntoALockedSessionStayHiddenUntilItUnlocks() async {
    await post(Notification.Name("com.apple.screenIsLocked"), in: distributedCenter)
    await post(NSWorkspace.screensDidSleepNotification, in: workspaceCenter)
    await post(NSWorkspace.screensDidWakeNotification, in: workspaceCenter)

    #expect(visibility?.canBeSeen == false)

    await post(Notification.Name("com.apple.screenIsUnlocked"), in: distributedCenter)

    #expect(visibility?.canBeSeen == true)
    #expect(changes == [false, true])
  }

  @Test func aWindowThatIsNotOnScreenCannotBeSeen() async {
    await post(NSWindow.didChangeOcclusionStateNotification, in: windowCenter, of: window)

    #expect(visibility?.canBeSeen == false)
  }

  @Test func theOcclusionOfAnotherWindowChangesNothing() async {
    await post(NSWindow.didChangeOcclusionStateNotification, in: windowCenter, of: NSWindow())

    #expect(visibility?.canBeSeen == true)
  }

  private func post(
    _ name: Notification.Name,
    in center: NotificationCenter,
    of object: NSWindow? = nil
  ) async {
    center.post(name: name, object: object)
    for _ in 0..<10 {
      await Task.yield()
    }
  }
}
