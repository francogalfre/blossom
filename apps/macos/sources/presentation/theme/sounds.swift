import Bridge

public enum ThemeSounds {
  public static func name(of badge: Badge) -> String {
    switch badge {
    case .needsYou: "Tink"
    case .failed: "Basso"
    case .done: "Pop"
    }
  }
}
