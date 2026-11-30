import AppKit
import Bridge
import Platform
import Presentation

@MainActor
final class Composition {
  private let panel: NotchPanel

  init() throws {
    let core = try Core.start(configurationPath: Self.configurationPath)
    let geometry = NotchGeometry(virtualSize: ThemeSizes.virtualNotch)
    let model = NotchModel(notchSize: geometry.frame.size)

    panel = NotchPanel(content: ShellView(model: model))
    panel.place(over: geometry.frame, trailingAllowance: ThemeSizes.earAllowance)

    Task {
      for await ear in core.ears() {
        model.ear = ear
      }
    }
  }

  private static var configurationPath: String {
    if let override = ProcessInfo.processInfo.environment["BLOSSOM_CONFIGURATION"] {
      return URL(fileURLWithPath: override).standardizedFileURL.path
    }
    return URL.applicationSupportDirectory.appending(path: "Blossom/configuration.json").path
  }
}
