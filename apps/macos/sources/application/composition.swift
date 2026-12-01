import AppKit
import Bridge
import Combine
import Platform
import Presentation

@MainActor
final class Composition {
  private let model: NotchModel
  private let panel: NotchPanel
  private let settings: SettingsModel
  private let settingsWindow: SettingsWindow
  private let loginItem = LoginItem(reconcilesAtLaunch: Composition.isReleaseBuild)
  private var preferences: Preferences?

  init() throws {
    let catalog = try LogoCatalog(contentsOf: Self.catalogLocation)
    let core = try Core.start(configurationPath: Self.configurationPath)
    weak var answeringPanel: NotchPanel?
    weak var openedSettingsWindow: SettingsWindow?
    let feedbackPlayer = FeedbackPlayer()
    let model = NotchModel(
      canAnswer: {
        answeringPanel?.canAnswer ?? false
      },
      send: { intent in
        core.send(intent: intent)
      },
      report: { signal in
        core.report(signal: signal)
      },
      play: { cue in
        if cue.playsSound {
          feedbackPlayer.play(soundNamed: ThemeSounds.name(of: cue.badge))
        }
        if cue.playsHaptic {
          feedbackPlayer.tap()
        }
      },
      showSettings: {
        openedSettingsWindow?.open()
      },
      terminate: {
        NSApplication.shared.terminate(nil)
      }
    )
    let panel = NotchPanel(
      armingDwell: ThemeMotion.requestArmingDwell,
      answerPause: ThemeMotion.requestAnswerPause,
      restDelay: ThemeMotion.peekRestDelay,
      leaveDelay: ThemeMotion.peekLeaveDelay
    ) { change in
      switch change {
      case .engaged: model.pointerEngaged()
      case .rested: model.pointerRested()
      case .left: model.pointerLeft()
      case .secondaryPressed: model.secondaryPressed()
      }
    }
    answeringPanel = panel
    panel.onKeyboardLost = {
      model.closeCommandBar()
    }
    panel.show(
      ShellView(model: model) { [weak panel] region in
        panel?.interact(
          within: region?.frame,
          canTakeKeys: region?.canTakeKeys ?? false,
          takesTheKeyboard: region?.takesTheKeyboard ?? false,
          hasOpenedWithoutAClick: region?.hasOpenedWithoutAClick ?? false,
          showing: region?.subject
        )
      }
      .environment(\.logoCatalog, catalog)
    )
    let settingsWindow = SettingsWindow(
      title: String(localized: "Blossom Settings"),
      size: ThemeSizes.settingsWindow
    )
    let shortcutRecorder = ShortcutRecorder()
    let settings = SettingsModel(
      version: Self.version,
      send: { intent in
        core.send(intent: intent)
      },
      record: { [weak settingsWindow] isRecording in
        if isRecording, let settingsWindow {
          shortcutRecorder.start(in: settingsWindow)
        } else {
          shortcutRecorder.cancel()
        }
      },
      revealConfiguration: {
        FileViewer.reveal(URL(fileURLWithPath: Self.configurationPath))
      }
    )
    shortcutRecorder.onOutcome = { [weak settings] outcome in
      switch outcome {
      case .recorded(let shortcut):
        settings?.shortcutRecorded(
          Shortcut(
            key: shortcut.key,
            holdsCommand: shortcut.holdsCommand,
            holdsControl: shortcut.holdsControl,
            holdsOption: shortcut.holdsOption,
            holdsShift: shortcut.holdsShift
          )
        )
      case .refused: settings?.shortcutRefused()
      case .cancelled: settings?.recordingCancelled()
      }
    }
    settingsWindow.show(SettingsView(model: settings).environment(\.logoCatalog, catalog))
    openedSettingsWindow = settingsWindow
    NSApplication.shared.mainMenu = ApplicationMenu(
      settingsTitle: String(localized: "Settings…"),
      quitTitle: String(localized: "Quit Blossom"),
      windowTitle: String(localized: "Window"),
      closeTitle: String(localized: "Close Window"),
      openSettings: {
        settingsWindow.open()
      },
      canQuit: {
        NSApplication.shared.isActive && !panel.isKeyWindow
      },
      quit: {
        NSApplication.shared.terminate(nil)
      }
    )
    self.model = model
    self.panel = panel
    self.settings = settings
    self.settingsWindow = settingsWindow

    Task { [weak self] in
      for await snapshot in core.snapshots() {
        model.show(snapshot)
        settings.show(snapshot.adapters)
        settings.show(hasUnsavedConfiguration: snapshot.hasUnsavedConfiguration)
        self?.follow(snapshot.preferences)
      }
    }

    Task {
      for await _ in Frontmost.presentationChanges.values {
        core.report(signal: .fullScreenChanged(isInFront: Frontmost.isFullScreen))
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
    let previousScreen = self.preferences?.screen
    self.preferences = preferences
    settings.show(preferences)
    settingsWindow.appearance =
      switch preferences.scheme {
      case .system: nil
      case .light: NSAppearance(named: .aqua)
      case .dark: NSAppearance(named: .darkAqua)
      }
    loginItem.follow(preferences.opensAtLogin)
    settings.show(isLoginItemRefused: loginItem.wasRefused)
    if preferences.screen != previousScreen {
      placeOverTheNotch()
    }
  }

  private func placeOverTheNotch() {
    guard let preferences else { return }
    let geometry = NotchGeometry(
      virtualSize: ThemeSizes.virtualNotch,
      isOnMainDisplay: preferences.screen == .main
    )
    model.notchSize = geometry.frame.size
    model.notchSideSpace = geometry.sideSpace
    panel.place(over: geometry.frame, canvas: ThemeSizes.canvas)
  }

  private static var isReleaseBuild: Bool {
    #if RELEASE
      true
    #else
      false
    #endif
  }

  private static var version: String {
    Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
  }

  private static var catalogLocation: URL {
    Bundle.main.bundleURL.appending(path: "Contents/Resources/catalog.json")
  }

  private static var configurationPath: String {
    if let override = ProcessInfo.processInfo.environment["BLOSSOM_CONFIGURATION"] {
      return URL(fileURLWithPath: override).standardizedFileURL.path
    }
    return URL.applicationSupportDirectory.appending(path: "Blossom/configuration.json").path
  }
}
