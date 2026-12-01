import ServiceManagement

@MainActor
public final class LoginItem {
  private let reconcilesAtLaunch: Bool
  private let isRegistered: () -> Bool
  private let register: () throws -> Void
  private let unregister: () throws -> Void
  private var opensAtLogin: Bool?

  public convenience init(reconcilesAtLaunch: Bool) {
    self.init(
      reconcilesAtLaunch: reconcilesAtLaunch,
      isRegistered: { LoginItem.isHeld(SMAppService.mainApp.status) },
      register: { try SMAppService.mainApp.register() },
      unregister: { try SMAppService.mainApp.unregister() }
    )
  }

  init(
    reconcilesAtLaunch: Bool,
    isRegistered: @escaping () -> Bool,
    register: @escaping () throws -> Void,
    unregister: @escaping () throws -> Void
  ) {
    self.reconcilesAtLaunch = reconcilesAtLaunch
    self.isRegistered = isRegistered
    self.register = register
    self.unregister = unregister
  }

  public func follow(_ opensAtLogin: Bool) {
    let previous = self.opensAtLogin
    self.opensAtLogin = opensAtLogin
    guard mustTellTheSystem(opensAtLogin, after: previous) else { return }
    try? opensAtLogin ? register() : unregister()
  }

  static func isHeld(_ status: SMAppService.Status) -> Bool {
    status == .enabled || status == .requiresApproval
  }

  private func mustTellTheSystem(_ opensAtLogin: Bool, after previous: Bool?) -> Bool {
    if let previous {
      return previous != opensAtLogin
    }
    return reconcilesAtLaunch && isRegistered() != opensAtLogin
  }
}
