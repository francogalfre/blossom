import Bridge
import Observation

@MainActor
@Observable
public final class SettingsModel {
  private(set) var preferences: Preferences?

  public init() {}

  public func show(_ preferences: Preferences) {
    self.preferences = preferences
  }
}
