import Carbon.HIToolbox
import Testing

@testable import Platform

@MainActor
struct GlobalShortcutTests {
  private final class Registrar: ShortcutRegistrar {
    var taken: Set<UInt32> = []
    private(set) var registered: [(keyCode: UInt32, modifiers: UInt32)] = []
    private(set) var registrationCount = 0

    func register(keyCode: UInt32, modifiers: UInt32) -> Bool {
      registrationCount += 1
      guard !taken.contains(keyCode) else { return false }
      registered = [(keyCode, modifiers)]
      return true
    }

    func unregister() {
      registered = []
    }
  }

  private let optionSpace = RecordedShortcut(
    key: "Space",
    holdsCommand: false,
    holdsControl: false,
    holdsOption: true,
    holdsShift: false
  )
  private let commandShiftK = RecordedShortcut(
    key: "K",
    holdsCommand: true,
    holdsControl: false,
    holdsOption: false,
    holdsShift: true
  )

  @Test func theShortcutIsRegisteredWithTheCodeOfItsKeyAndItsModifiers() {
    let registrar = Registrar()
    let shortcut = global(registrar)

    #expect(shortcut.follow(optionSpace) == .registered)
    #expect(registrar.registered.map(\.keyCode) == [UInt32(kVK_Space)])
    #expect(registrar.registered.map(\.modifiers) == [UInt32(optionKey)])

    #expect(shortcut.follow(commandShiftK) == .registered)
    #expect(registrar.registered.map(\.keyCode) == [UInt32(kVK_ANSI_K)])
    #expect(registrar.registered.map(\.modifiers) == [UInt32(cmdKey | shiftKey)])

    #expect(shortcut.follow(nil) == .unregistered)
    #expect(registrar.registered.isEmpty)
  }

  @Test func theSameShortcutIsRegisteredOnce() {
    let registrar = Registrar()
    let shortcut = global(registrar)

    _ = shortcut.follow(optionSpace)
    _ = shortcut.follow(optionSpace)

    #expect(registrar.registrationCount == 1)
    #expect(shortcut.follow(nil) == .unregistered)
  }

  @Test func aShortcutAnotherAppHoldsIsReportedAsTakenAndNothingStaysRegistered() {
    let registrar = Registrar()
    registrar.taken = [UInt32(kVK_ANSI_K)]
    let shortcut = global(registrar)
    _ = shortcut.follow(optionSpace)

    #expect(shortcut.follow(commandShiftK) == .taken)
    #expect(shortcut.follow(commandShiftK) == .taken)
    #expect(registrar.registered.isEmpty)
  }

  @Test func aKeyTheLayoutCannotTypeRegistersNothing() {
    let registrar = Registrar()
    let shortcut = GlobalShortcut(registrar: registrar) { _ in nil }

    #expect(shortcut.follow(commandShiftK) == .unregistered)
    #expect(registrar.registrationCount == 0)
  }

  @Test func aKeyIsFoundByItsNameOrByWhatTheLayoutTypes() {
    let typing: (UInt16, Bool) -> String? = { keyCode, holdsShift in
      switch (Int(keyCode), holdsShift) {
      case (kVK_ANSI_K, _): "k"
      case (kVK_ANSI_1, false): "1"
      case (kVK_ANSI_1, true): "!"
      default: nil
      }
    }

    #expect(ShortcutKeys.code(of: "Space", typing: typing) == UInt16(kVK_Space))
    #expect(ShortcutKeys.code(of: "F5", typing: typing) == UInt16(kVK_F5))
    #expect(ShortcutKeys.code(of: "K", typing: typing) == UInt16(kVK_ANSI_K))
    #expect(ShortcutKeys.code(of: "!", typing: typing) == UInt16(kVK_ANSI_1))
    #expect(ShortcutKeys.code(of: "Q", typing: typing) == nil)
  }

  private func global(_ registrar: Registrar) -> GlobalShortcut {
    GlobalShortcut(registrar: registrar) { key in
      ShortcutKeys.code(of: key) { keyCode, _ in
        Int(keyCode) == kVK_ANSI_K ? "k" : nil
      }
    }
  }
}
