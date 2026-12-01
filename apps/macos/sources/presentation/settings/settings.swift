import Bridge
import Observation

@MainActor
@Observable
public final class SettingsModel {
  private(set) var preferences: Preferences?
  private let send: (Intent) -> Void

  public init(send: @escaping (Intent) -> Void) {
    self.send = send
  }

  public func show(_ preferences: Preferences) {
    self.preferences = preferences
  }

  func change(_ change: PreferenceChange) {
    send(.changePreference(change: change))
  }
}
