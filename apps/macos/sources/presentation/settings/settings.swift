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
  private(set) var wasShortcutTaken = false
  private let send: (Intent) -> Void
  private let record: (Bool) -> Void

  public init(
    version: String,
    send: @escaping (Intent) -> Void,
    record: @escaping (Bool) -> Void
  ) {
    self.version = version
    self.send = send
    self.record = record
  }

  public func show(_ preferences: Preferences) {
    self.preferences = preferences
  }

  public func shortcutRecorded(_ shortcut: Shortcut) {
    isRecordingShortcut = false
    change(.commandShortcut(shortcut: shortcut))
  }

  public func shortcutRefused() {
    isRecordingShortcut = false
    wasShortcutRefused = true
  }

  public func shortcutTaken() {
    isRecordingShortcut = false
    wasShortcutTaken = true
  }

  public func recordingCancelled() {
    isRecordingShortcut = false
  }

  func change(_ change: PreferenceChange) {
    send(.changePreference(change: change))
  }

  func toggleRecording() {
    wasShortcutRefused = false
    wasShortcutTaken = false
    isRecordingShortcut.toggle()
    record(isRecordingShortcut)
  }
}
