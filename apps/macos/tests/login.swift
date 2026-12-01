import Testing

@testable import Platform

@MainActor
struct LoginItemTests {
  private struct Refusal: Error {}

  @MainActor
  private final class System {
    var calls: [String] = []
  }

  @Test func thePreferenceItStartsWithTellsTheSystemNothing() {
    let system = System()
    let item = item(of: system)

    item.follow(true)
    item.follow(true)

    #expect(system.calls.isEmpty)
  }

  @Test func aPreferenceThatChangesIsToldToTheSystemOnce() {
    let system = System()
    let item = item(of: system)
    item.follow(true)

    item.follow(false)
    item.follow(false)
    item.follow(true)

    #expect(system.calls == ["unregister", "register"])
  }

  @Test func aSystemThatRefusesDoesNotStopTheNextChange() {
    let system = System()
    let item = LoginItem(
      register: { system.calls.append("register") },
      unregister: { throw Refusal() }
    )
    item.follow(true)

    item.follow(false)
    item.follow(true)

    #expect(system.calls == ["register"])
  }

  private func item(of system: System) -> LoginItem {
    LoginItem(
      register: { system.calls.append("register") },
      unregister: { system.calls.append("unregister") }
    )
  }
}
