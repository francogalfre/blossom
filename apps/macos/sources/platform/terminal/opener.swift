import AppKit

public enum TerminalOpener {
  @MainActor
  public static func bringForward(bundleIdentifier: String) {
    guard
      let application = NSWorkspace.shared.urlForApplication(
        withBundleIdentifier: bundleIdentifier)
    else {
      return
    }
    let configuration = NSWorkspace.OpenConfiguration()
    configuration.activates = true
    NSWorkspace.shared.openApplication(at: application, configuration: configuration)
  }
}
