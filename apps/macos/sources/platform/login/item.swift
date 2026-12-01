import ServiceManagement

@MainActor
public final class LoginItem {
  private let register: () throws -> Void
  private let unregister: () throws -> Void
  private var opensAtLogin: Bool?

  public convenience init() {
    self.init(
      register: { try SMAppService.mainApp.register() },
      unregister: { try SMAppService.mainApp.unregister() }
    )
  }

  init(register: @escaping () throws -> Void, unregister: @escaping () throws -> Void) {
    self.register = register
    self.unregister = unregister
  }

  public func follow(_ opensAtLogin: Bool) {
    let previous = self.opensAtLogin
    self.opensAtLogin = opensAtLogin
    guard let previous, previous != opensAtLogin else { return }
    try? opensAtLogin ? register() : unregister()
  }
}
