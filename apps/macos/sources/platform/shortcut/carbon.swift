import Carbon.HIToolbox

@MainActor
public final class CarbonShortcutRegistrar: ShortcutRegistrar {
  private static let signature = "blsm".utf8.reduce(OSType(0)) { $0 << 8 | OSType($1) }

  private let onPress: () -> Void
  private var hotKey: EventHotKeyRef?
  private var handler: EventHandlerRef?

  public init(onPress: @escaping () -> Void) {
    self.onPress = onPress
  }

  public func register(keyCode: UInt32, modifiers: UInt32) -> Bool {
    unregister()
    listenForPresses()
    var reference: EventHotKeyRef?
    let status = RegisterEventHotKey(
      keyCode,
      modifiers,
      EventHotKeyID(signature: Self.signature, id: 1),
      GetApplicationEventTarget(),
      OptionBits(kEventHotKeyExclusive),
      &reference
    )
    hotKey = reference
    return status == noErr
  }

  public func unregister() {
    if let hotKey {
      UnregisterEventHotKey(hotKey)
    }
    hotKey = nil
  }

  private func listenForPresses() {
    guard handler == nil else { return }
    var pressed = EventTypeSpec(
      eventClass: OSType(kEventClassKeyboard),
      eventKind: UInt32(kEventHotKeyPressed)
    )
    InstallEventHandler(
      GetApplicationEventTarget(),
      { _, _, registrar in
        guard let registrar else { return OSStatus(eventNotHandledErr) }
        let pressedRegistrar = Unmanaged<CarbonShortcutRegistrar>.fromOpaque(registrar)
          .takeUnretainedValue()
        MainActor.assumeIsolated {
          pressedRegistrar.onPress()
        }
        return noErr
      },
      1,
      &pressed,
      Unmanaged.passUnretained(self).toOpaque(),
      &handler
    )
  }
}
