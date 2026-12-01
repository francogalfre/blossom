import ServiceManagement
import Testing

@testable import Platform

@MainActor
struct LoginItemTests {
  private struct Refusal: Error {}

  @MainActor
  private final class System {
    var isRegistered: Bool
    var calls: [String] = []

    init(isRegistered: Bool = false) {
      self.isRegistered = isRegistered
    }
  }

  @Test func aDevelopmentBuildTellsTheSystemNothingWhenItStarts() {
    let system = System()
    let registered = System(isRegistered: true)
    let item = item(of: system, reconcilesAtLaunch: false)

    item.follow(true)
    item.follow(true)
    self.item(of: registered, reconcilesAtLaunch: false).follow(false)

    #expect(system.calls.isEmpty)
    #expect(registered.calls.isEmpty)
  }

  @Test func aPreferenceThatChangesIsToldToTheSystemOnce() {
    let system = System()
    let item = item(of: system, reconcilesAtLaunch: false)
    item.follow(true)

    item.follow(false)
    item.follow(false)
    item.follow(true)

    #expect(system.calls == ["unregister", "register"])
  }

  @Test func aRefusalIsRememberedUntilARequestIsAcceptedAndDoesNotStopTheNextChange() {
    let system = System(isRegistered: true)
    let item = LoginItem(
      reconcilesAtLaunch: false,
      isRegistered: { system.isRegistered },
      register: { system.calls.append("register") },
      unregister: { throw Refusal() }
    )
    item.follow(true)

    item.follow(false)
    #expect(item.wasRefused)
    item.follow(false)
    #expect(item.wasRefused)
    item.follow(true)

    #expect(system.calls == ["register"])
    #expect(!item.wasRefused)
  }

  @Test func aReleaseBuildAddsItselfWhenTheSwitchIsOnAndTheSystemLacksIt() {
    let system = System(isRegistered: false)
    let item = item(of: system, reconcilesAtLaunch: true)

    item.follow(true)
    item.follow(true)

    #expect(system.calls == ["register"])
  }

  @Test func aReleaseBuildTakesItselfOutWhenTheSwitchIsOffAndTheSystemHasIt() {
    let system = System(isRegistered: true)
    let item = item(of: system, reconcilesAtLaunch: true)

    item.follow(false)
    item.follow(true)

    #expect(system.calls == ["unregister", "register"])
  }

  @Test func aReleaseBuildThatAgreesWithTheSystemTellsItNothing() {
    let registered = System(isRegistered: true)
    let absent = System(isRegistered: false)

    item(of: registered, reconcilesAtLaunch: true).follow(true)
    item(of: absent, reconcilesAtLaunch: true).follow(false)

    #expect(registered.calls.isEmpty)
    #expect(absent.calls.isEmpty)
  }

  @Test func aRequestThatFailsWhileTheSystemAlreadyAgreesIsNotARefusal() {
    let system = System(isRegistered: false)
    let item = LoginItem(
      reconcilesAtLaunch: false,
      isRegistered: { system.isRegistered },
      register: { throw Refusal() },
      unregister: { throw Refusal() }
    )
    item.follow(true)

    item.follow(false)
    #expect(!item.wasRefused)

    system.isRegistered = true
    item.follow(true)
    #expect(!item.wasRefused)

    item.follow(false)
    #expect(item.wasRefused)
  }

  @Test func aRefusalAtLaunchIsRememberedAndDoesNotStopTheNextChange() {
    let system = System(isRegistered: false)
    let item = LoginItem(
      reconcilesAtLaunch: true,
      isRegistered: { system.isRegistered },
      register: { throw Refusal() },
      unregister: { system.calls.append("unregister") }
    )

    item.follow(true)
    #expect(item.wasRefused)
    item.follow(false)

    #expect(system.calls == ["unregister"])
    #expect(!item.wasRefused)
  }

  @Test func anItemTheSystemHoldsForApprovalCountsAsThere() {
    #expect(LoginItem.isHeld(.enabled))
    #expect(LoginItem.isHeld(.requiresApproval))
    #expect(!LoginItem.isHeld(.notRegistered))
    #expect(!LoginItem.isHeld(.notFound))
  }

  private func item(of system: System, reconcilesAtLaunch: Bool) -> LoginItem {
    LoginItem(
      reconcilesAtLaunch: reconcilesAtLaunch,
      isRegistered: { system.isRegistered },
      register: { system.calls.append("register") },
      unregister: { system.calls.append("unregister") }
    )
  }
}
