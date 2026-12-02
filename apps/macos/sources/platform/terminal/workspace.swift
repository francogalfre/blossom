import AppKit

public protocol TerminalWorkspace: Sendable {
  func location(of bundleIdentifier: String) -> URL?
  func bringForward(_ bundleIdentifier: String) -> Bool
  func open(_ folder: URL, with bundleIdentifier: String) -> Bool
  func regularApplication(of process: Int32) -> String?
  func folder(of process: Int32, controlledBy device: String) -> URL?
}

public struct SystemTerminalWorkspace: TerminalWorkspace {
  public init() {}

  public func location(of bundleIdentifier: String) -> URL? {
    NSWorkspace.shared.urlForApplication(withBundleIdentifier: bundleIdentifier)
  }

  public func bringForward(_ bundleIdentifier: String) -> Bool {
    guard isRunning(bundleIdentifier), let application = location(of: bundleIdentifier) else {
      return false
    }
    DispatchQueue.main.async {
      NSWorkspace.shared.openApplication(at: application, configuration: Self.activating)
    }
    return true
  }

  public func open(_ folder: URL, with bundleIdentifier: String) -> Bool {
    guard isRunning(bundleIdentifier), let application = location(of: bundleIdentifier) else {
      return false
    }
    DispatchQueue.main.async {
      NSWorkspace.shared.open(
        [folder], withApplicationAt: application, configuration: Self.activating)
    }
    return true
  }

  public func regularApplication(of process: Int32) -> String? {
    guard process != getpid(),
      let application = NSRunningApplication(processIdentifier: process),
      application.activationPolicy == .regular
    else { return nil }
    return application.bundleIdentifier
  }

  public func folder(of process: Int32, controlledBy device: String) -> URL? {
    ProcessFolder.of(process, controlledBy: device)
  }

  private static var activating: NSWorkspace.OpenConfiguration {
    let configuration = NSWorkspace.OpenConfiguration()
    configuration.activates = true
    return configuration
  }

  private func isRunning(_ bundleIdentifier: String) -> Bool {
    !NSRunningApplication.runningApplications(withBundleIdentifier: bundleIdentifier).isEmpty
  }
}
