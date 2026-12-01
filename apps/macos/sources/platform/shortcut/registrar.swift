@MainActor
public protocol ShortcutRegistrar: AnyObject {
  func register(keyCode: UInt32, modifiers: UInt32) -> Bool
  func unregister()
}
