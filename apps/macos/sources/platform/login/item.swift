import ServiceManagement

@MainActor
public final class LoginItem {
  private let reconcilesAtLaunch: Bool
  private let isRegistered: () -> Bool
  private let register: () throws -> Void
  private let unregister: () throws -> Void
  public private(set) var wasRefused = false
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
    do {
      try opensAtLogin ? register() : unregister()
      wasRefused = false
    } catch {
      wasRefused = isRegistered() != opensAtLogin
    }
  }

  public static var isHeldByTheSystem: Bool {
    isHeld(SMAppService.mainApp.status)
  }

  public static func leave() -> Bool {
    (try? SMAppService.mainApp.unregister()) != nil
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
