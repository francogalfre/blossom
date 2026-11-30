import AppKit

@MainActor
final class ApplicationDelegate: NSObject, NSApplicationDelegate {
  private var composition: Composition?

  func applicationDidFinishLaunching(_ notification: Notification) {
    do {
      composition = try Composition()
    } catch {
      NSApplication.shared.presentError(error)
      NSApplication.shared.terminate(nil)
    }
  }
}
