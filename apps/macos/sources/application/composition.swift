import AppKit
import Bridge
import Platform
import Presentation

@MainActor
final class Composition {
  private let model: NotchModel
  private let panel: NotchPanel

  init() throws {
    let core = try Core.start(configurationPath: Self.configurationPath)
    weak var answeringPanel: NotchPanel?
    let model = NotchModel(
      canAnswer: {
        answeringPanel?.canAnswer ?? false
      },
      send: { intent in
        core.send(intent: intent)
      }
    )
    let panel = NotchPanel(
      armingDwell: ThemeMotion.requestArmingDwell,
      answerPause: ThemeMotion.requestAnswerPause
    ) {
      model.pointerEngaged()
    }
    answeringPanel = panel
    panel.show(
      ShellView(model: model) { [weak panel] region in
        panel?.interact(
          within: region?.frame,
          canTakeKeys: region?.canTakeKeys ?? false,
          showing: region?.subject
        )
      }
    )
    self.model = model
    self.panel = panel
    placeOverTheNotch()

    Task {
      for await snapshot in core.snapshots() {
        model.show(snapshot)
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
    panel.place(over: geometry.frame, canvas: ThemeSizes.canvas)
  }

  private static var configurationPath: String {
    if let override = ProcessInfo.processInfo.environment["BLOSSOM_CONFIGURATION"] {
      return URL(fileURLWithPath: override).standardizedFileURL.path
    }
    return URL.applicationSupportDirectory.appending(path: "Blossom/configuration.json").path
  }
}
