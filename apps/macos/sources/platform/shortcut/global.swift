import Carbon.HIToolbox

@MainActor
public final class GlobalShortcut {
  private let registrar: any ShortcutRegistrar
  private let keyCode: (String) -> UInt16?
  private var followed: RecordedShortcut?
  private var registration = ShortcutRegistration.unregistered

  public init(registrar: any ShortcutRegistrar, keyCode: @escaping (String) -> UInt16?) {
    self.registrar = registrar
    self.keyCode = keyCode
  }

  public func follow(_ shortcut: RecordedShortcut?) -> ShortcutRegistration {
    guard shortcut != followed else { return registration }
    followed = shortcut
    registrar.unregister()
    registration = register(shortcut)
    return registration
  }

  private func register(_ shortcut: RecordedShortcut?) -> ShortcutRegistration {
    guard let shortcut, let code = keyCode(shortcut.key) else { return .unregistered }
    let modifiers = [
      (shortcut.holdsCommand, cmdKey),
      (shortcut.holdsControl, controlKey),
      (shortcut.holdsOption, optionKey),
      (shortcut.holdsShift, shiftKey),
    ]
    .filter(\.0)
    .reduce(0) { $0 | $1.1 }
    let isRegistered = registrar.register(keyCode: UInt32(code), modifiers: UInt32(modifiers))
    return isRegistered ? .registered : .taken
  }
}
