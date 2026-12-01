import Bridge
import Observation

@MainActor
@Observable
public final class SettingsModel {
  let version: String
  var section = SettingsSection.general
  private(set) var preferences: Preferences?
  private(set) var isRecordingShortcut = false
  private(set) var wasShortcutRefused = false
  private(set) var adapters: [Adapter] = []
  private(set) var isAddingAgent = false
  var agentCommandLine = ""
  private let send: (Intent) -> Void
  private let record: (Bool) -> Void
  private let revealConfiguration: () -> Void

  public init(
    version: String,
    send: @escaping (Intent) -> Void,
    record: @escaping (Bool) -> Void,
    revealConfiguration: @escaping () -> Void
  ) {
    self.version = version
    self.send = send
    self.record = record
    self.revealConfiguration = revealConfiguration
  }

  public func show(_ preferences: Preferences) {
    self.preferences = preferences
  }

  public func show(_ adapters: [Adapter]) {
    self.adapters = adapters
  }

  public func shortcutRecorded(_ shortcut: Shortcut) {
    isRecordingShortcut = false
    change(.commandShortcut(shortcut: shortcut))
  }

  public func shortcutRefused() {
    isRecordingShortcut = false
    wasShortcutRefused = true
  }

  public func recordingCancelled() {
    isRecordingShortcut = false
  }

  func change(_ change: PreferenceChange) {
    send(.changePreference(change: change))
  }

  func toggleRecording() {
    wasShortcutRefused = false
    isRecordingShortcut.toggle()
    record(isRecordingShortcut)
  }

  func switchAdapter(_ adapter: Adapter, isOn: Bool) {
    send(.switchAdapter(adapterIdentifier: adapter.identifier, isOn: isOn))
  }

  func restartAdapter(_ adapter: Adapter) {
    send(.restartAdapter(adapterIdentifier: adapter.identifier))
  }

  func removeAdapter(_ adapter: Adapter) {
    send(.removeAdapter(adapterIdentifier: adapter.identifier))
  }

  func beginAddingAgent() {
    isAddingAgent = true
  }

  func cancelAddingAgent() {
    isAddingAgent = false
    agentCommandLine = ""
  }

  func addAgent() {
    send(.addAdapter(commandLine: agentCommandLine))
    cancelAddingAgent()
  }

  func editConfiguration() {
    revealConfiguration()
  }
}
