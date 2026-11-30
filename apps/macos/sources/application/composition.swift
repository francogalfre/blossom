import AppKit
import Bridge
import Platform
import Presentation

@MainActor
final class Composition {
  private let model = NotchModel()
  private let panel: NotchPanel

  init() throws {
    let core = try Core.start(configurationPath: Self.configurationPath)
    panel = NotchPanel(content: ShellView(model: model))
    placeOverTheNotch()

    Task { [model] in
      for await snapshot in core.snapshots() {
        model.ear = snapshot.ear
      }
    }

    Task { [weak self] in
      let screenChanges = NotificationCenter.default.notifications(
        named: NSApplication.didChangeScreenParametersNotification
      )
      for await _ in screenChanges {
        self?.placeOverTheNotch()
      }
    }
  }

  private func placeOverTheNotch() {
    let geometry = NotchGeometry(virtualSize: ThemeSizes.virtualNotch)
    model.notchSize = geometry.frame.size
    panel.place(over: geometry.frame, trailingAllowance: ThemeSizes.earAllowance)
  }

  private static var configurationPath: String {
    if let override = ProcessInfo.processInfo.environment["BLOSSOM_CONFIGURATION"] {
      return URL(fileURLWithPath: override).standardizedFileURL.path
    }
    return URL.applicationSupportDirectory.appending(path: "Blossom/configuration.json").path
  }
}
