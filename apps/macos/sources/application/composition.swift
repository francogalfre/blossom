import AppKit
import Bridge
import Platform
import Presentation

@MainActor
final class Composition {
  private let model: NotchModel
  private let panel: NotchPanel
  private let settings: SettingsModel
  private let settingsWindow: SettingsWindow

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
    let settings = SettingsModel()
    let settingsWindow = SettingsWindow(
      title: String(localized: "Blossom Settings"),
      size: ThemeSizes.settingsWindow
    )
    settingsWindow.show(SettingsView(model: settings))
    NSApplication.shared.mainMenu = ApplicationMenu(
      settingsTitle: String(localized: "Settings…"),
      windowTitle: String(localized: "Window"),
      closeTitle: String(localized: "Close Window")
    ) {
      settingsWindow.open()
    }
    self.model = model
    self.panel = panel
    self.settings = settings
    self.settingsWindow = settingsWindow
    placeOverTheNotch()

    Task { [weak self] in
      for await snapshot in core.snapshots() {
        model.show(snapshot)
        self?.follow(snapshot.preferences)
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

  private func follow(_ preferences: Preferences) {
    settings.show(preferences)
    settingsWindow.appearance =
      switch preferences.scheme {
      case .system: nil
      case .light: NSAppearance(named: .aqua)
      case .dark: NSAppearance(named: .darkAqua)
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
