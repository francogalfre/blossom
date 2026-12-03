import AppKit
import Bridge
import Combine
import Platform
import Presentation

@MainActor
final class Composition {
  private let core: Core
  private let model: NotchModel
  private let panel: NotchPanel
  private let settings: SettingsModel
  private let settingsWindow: SettingsWindow
  private let shortcutRecorder: ShortcutRecorder
  private let globalShortcut: GlobalShortcut
  private let loginItem = LoginItem(reconcilesAtLaunch: Composition.isReleaseBuild)
  private let screenFilling: ScreenFilling
  private var preferences: Preferences?
  private var screenChanges: ScreenChanges?
  private var screenVisibility: ScreenVisibility?
  private var menuBarHeights = MenuBarHeights()

  init() throws {
    let identity = try Identity(bundle: .main)
    let catalog = try LogoCatalog(contentsOf: Self.catalogLocation)
    let configurationPath = Self.configurationPath(in: identity)
    let core = try Core.start(
      configurationPath: configurationPath,
      applicationPath: Bundle.main.bundleURL.path,
      homePath: FileManager.default.homeDirectoryForCurrentUser.path
    )
    core.keepCredentialsIn(
      keeper: KeychainCredentials(keychain: Keychain(service: identity.credentialService)))
    core.jumpWith(jumper: TerminalJumps { signal in core.report(signal: signal) })
    weak var answeringPanel: NotchPanel?
    weak var openedSettingsWindow: SettingsWindow?
    weak var openedSettings: SettingsModel?
    let feedbackPlayer = FeedbackPlayer()
    let model = NotchModel(
      isArmed: { subject in
        answeringPanel?.isArmed(for: subject) ?? false
      },
      canAnswer: { subject in
        answeringPanel?.canAnswer(subject) ?? false
      },
      canBeChosen: { subject in
        answeringPanel?.canBeChosen(subject) ?? false
      },
      send: { intent in
        core.send(intent: intent)
      },
      report: { signal in
        core.report(signal: signal)
      },
      play: { cue in
        if let sound = cue.sound {
          feedbackPlayer.play(soundNamed: ThemeSounds.name(of: sound))
        }
        if cue.playsHaptic {
          feedbackPlayer.tap()
        }
      },
      showSettings: {
        openedSettingsWindow?.open()
      },
      bringOwnAgent: {
        openedSettings?.showAgents(addingOne: true)
        openedSettingsWindow?.open()
      },
      useAnotherShortcut: {
        openedSettingsWindow?.open()
        openedSettings?.showShortcuts()
      },
      terminate: {
        NSApplication.shared.terminate(nil)
      }
    )
    let panel = NotchPanel(
      armingDwell: ThemeMotion.requestArmingDwell,
      answerPause: ThemeMotion.requestAnswerPause,
      restDelay: ThemeMotion.peekRestDelay,
      leaveDelay: ThemeMotion.peekLeaveDelay,
      swipeAxisLock: ThemeGesture.swipeAxisLock,
      swipeDominance: ThemeGesture.swipeDominance,
      swipeDistance: ThemeGesture.swipeDistance
    ) { change in
      switch change {
      case .engaged: model.pointerEngaged()
      case .rested: model.pointerRested()
      case .left: model.pointerLeft()
      case .secondaryPressed: model.secondaryPressed()
      case .swipedDown: core.send(intent: .openPeek)
      case .swipedUp: core.send(intent: .closePeek)
      }
    }
    answeringPanel = panel
    model.folderChooser = FolderPanel()
    panel.onKeyboardLost = {
      model.keyboardLost()
    }
    panel.onKeyPressed = { pressed in
      model.press(
        Keystroke(
          typed: pressed.typed,
          latin: pressed.latin,
          digitPosition: pressed.digitPosition,
          holdsShift: pressed.holdsShift,
          holdsAnotherModifier: pressed.holdsAnotherModifier
        )
      )
    }
    panel.onPointerOverToastChange = { isOver in
      model.pointerOverToastChanged(isOver)
    }
    panel.onEscapePressed = {
      model.stepBack()
    }
    panel.onLeftArrowPressed = {
      model.goBack()
    }
    panel.show(
      ShellView(model: model) { [weak panel] region in
        panel?.interact(
          within: region?.frame,
          canTakeKeys: region?.canTakeKeys ?? false,
          takesTheKeyboard: region?.takesTheKeyboard ?? false,
          hasOpenedWithoutAClick: region?.hasOpenedWithoutAClick ?? false,
          keepsTheKeysWhereItWas: region?.keepsTheKeysWhereItWas ?? false,
          showing: region?.subject
        )
      } onToastRegionChange: { [weak panel] region in
        panel?.watchThePointer(overTheToastIn: region)
      }
      .environment(\.logoCatalog, catalog)
    )
    let settingsWindow = SettingsWindow(
      title: String(localized: "Blossom Settings"),
      size: ThemeSizes.settingsWindow
    )
    let shortcutRecorder = ShortcutRecorder()
    let globalShortcut = GlobalShortcut(
      registrar: CarbonShortcutRegistrar {
        model.toggleCommandBar()
      },
      keyCode: ShortcutKeys.codeOnTheCurrentLayout
    )
    let diagnosticContext = DiagnosticContext(
      identity: identity.name,
      version: Self.version,
      commit: identity.commit,
      systemVersion: Machine.systemVersion,
      model: Machine.model
    )
    let updater = Updater()
    let settings = SettingsModel(
      version: Self.version,
      send: { intent in
        core.send(intent: intent)
      },
      record: { [weak settingsWindow] isRecording in
        if isRecording, let settingsWindow {
          _ = globalShortcut.follow(nil)
          shortcutRecorder.start(in: settingsWindow)
        } else {
          shortcutRecorder.cancel()
        }
      },
      revealConfiguration: {
        FileViewer.reveal(URL(fileURLWithPath: configurationPath))
      },
      pickPlugin: { [weak settingsWindow] picked in
        guard let settingsWindow else { return }
        FilePicker.pick(
          fileWithExtensions: core.pluginFileExtensions(),
          prompt: String(localized: "Add"),
          in: settingsWindow,
          picked: picked
        )
      },
      keepCredential: { plugin, host, secret in
        core.keepCredential(pluginIdentifier: plugin, host: host, secret: secret)
      },
      pickFolder: { [weak settingsWindow] picked in
        guard let settingsWindow else { return }
        FilePicker.pickFolder(
          prompt: String(localized: "Choose"),
          in: settingsWindow,
          picked: picked
        )
      },
      copy: { text in
        Pasteboard.copy(text)
      },
      checkUpdates: {
        updater.checkForUpdates()
      }
    )
    settingsWindow.show(SettingsView(model: settings).environment(\.logoCatalog, catalog))
    openedSettingsWindow = settingsWindow
    openedSettings = settings
    NSApplication.shared.mainMenu = ApplicationMenu(
      settingsTitle: String(localized: "Settings…"),
      quitTitle: String(localized: "Quit Blossom"),
      windowTitle: String(localized: "Window"),
      closeTitle: String(localized: "Close Window"),
      openSettings: {
        settingsWindow.open()
      },
      canQuit: {
        NSApplication.shared.isActive && settingsWindow.isVisible && !panel.isKeyWindow
      },
      quit: {
        NSApplication.shared.terminate(nil)
      }
    )
    self.core = core
    self.model = model
    self.panel = panel
    self.settings = settings
    self.settingsWindow = settingsWindow
    self.shortcutRecorder = shortcutRecorder
    self.globalShortcut = globalShortcut
    let place = ApplicationPlace(of: Bundle.main.bundleURL)
    core.report(
      signal: .updateConditionsReported(
        conditions: UpdateConditions(
          isReleaseBuild: Self.isReleaseBuild,
          publicKey: Updater.publicKey,
          isTranslocated: place.isTranslocated,
          isOnReadOnlyVolume: place.isOnReadOnlyVolume,
          canWriteTheFolder: place.canWriteTheFolder
        )
      )
    )
    screenFilling = ScreenFilling { isInFront in
      core.report(signal: .screenFillingChanged(isInFront: isInFront))
    }
    shortcutRecorder.onOutcome = { [weak self] outcome in
      self?.recordingEnded(with: outcome)
    }

    Task { [weak self] in
      for await snapshot in core.snapshots() {
        model.show(snapshot)
        settings.show(
          snapshot.adapters,
          available: snapshot.availableAdapters,
          repositories: snapshot.repositories
        )
        settings.show(snapshot.plugins, rejection: snapshot.pluginRejection)
        settings.show(grants: snapshot.pluginGrants)
        settings.show(refusedFolder: snapshot.pluginRefusedFolder)
        settings.show(refusedSetting: snapshot.pluginRefusedSetting)
        settings.show(unkeptCredential: snapshot.pluginUnkeptCredential)
        settings.show(catalog: snapshot.catalog)
        settings.show(adapterCatalog: snapshot.adapterCatalog)
        settings.show(hasUnsavedConfiguration: snapshot.hasUnsavedConfiguration)
        settings.show(diagnostic: core.diagnostic(context: diagnosticContext))
        settings.show(updates: snapshot.updates)
        if case .allowed(let checksAutomatically) = snapshot.updates {
          updater.allow(checkingAutomatically: checksAutomatically)
        }
        self?.follow(snapshot.preferences)
      }
    }

    Task {
      for await _ in Frontmost.presentationChanges.values {
        core.report(signal: .fullScreenChanged(isInFront: Frontmost.isFullScreen))
      }
    }

    screenChanges = ScreenChanges(notificationCenter: .default) { [weak self] in
      self?.placeOverTheNotch()
    }
    screenVisibility = ScreenVisibility(
      workspaceCenter: NSWorkspace.shared.notificationCenter,
      distributedCenter: DistributedNotificationCenter.default(),
      windowCenter: .default,
      window: panel
    ) { [weak self] canBeSeen in
      self?.visibilityChanged(canBeSeen: canBeSeen)
    }
  }

  func openSettings() {
    settingsWindow.open()
  }

  func shutDown() {
    core.shutDown()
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
    registerTheCommandShortcut()
    if preferences.screen != previousScreen {
      placeOverTheNotch()
    }
    watchTheAppsThatFillTheScreen()
  }

  private func watchTheAppsThatFillTheScreen() {
    let isCounted =
      preferences.map { $0.hidesInFullScreen && $0.countsAppsThatFillTheScreen } ?? false
    screenFilling.follow(isCounted: isCounted, canBeSeen: screenVisibility?.canBeSeen != false)
  }

  private func visibilityChanged(canBeSeen: Bool) {
    panel.visibilityChanged(canBeSeen: canBeSeen)
    model.canBeSeen = canBeSeen
    watchTheAppsThatFillTheScreen()
    if canBeSeen {
      placeOverTheNotch()
    }
  }

  private func recordingEnded(with outcome: ShortcutOutcome) {
    switch outcome {
    case .recorded(let recorded):
      if globalShortcut.follow(recorded) == .taken {
        settings.shortcutTaken()
        registerTheCommandShortcut()
      } else {
        settings.shortcutRecorded(
          Shortcut(
            key: recorded.key,
            holdsCommand: recorded.holdsCommand,
            holdsControl: recorded.holdsControl,
            holdsOption: recorded.holdsOption,
            holdsShift: recorded.holdsShift
          )
        )
      }
    case .refused:
      settings.shortcutRefused()
      registerTheCommandShortcut()
    case .cancelled:
      settings.recordingCancelled()
      registerTheCommandShortcut()
    }
  }

  private func registerTheCommandShortcut() {
    guard let shortcut = preferences?.commandShortcut, !shortcutRecorder.isRecording else { return }
    let global =
      canBeGlobal(shortcut: shortcut)
      ? RecordedShortcut(
        key: shortcut.key,
        holdsCommand: shortcut.holdsCommand,
        holdsControl: shortcut.holdsControl,
        holdsOption: shortcut.holdsOption,
        holdsShift: shortcut.holdsShift
      ) : nil
    if globalShortcut.follow(global) == .taken {
      settings.shortcutTaken()
    }
  }

  private func placeOverTheNotch() {
    guard let preferences else { return }
    let geometry = NotchGeometry(
      virtualWidth: ThemeSizes.virtualNotchWidth,
      isOnMainDisplay: preferences.screen == .main,
      menuBarHeights: &menuBarHeights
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

  static var catalogLocation: URL {
    Bundle.main.bundleURL.appending(path: "Contents/Resources/catalog.json")
  }

  private static func configurationPath(in identity: Identity) -> String {
    if let override = ProcessInfo.processInfo.environment["BLOSSOM_CONFIGURATION"] {
      return URL(fileURLWithPath: override).standardizedFileURL.path
    }
    return identity.dataFolder.appending(path: "configuration.json").path
  }
}
