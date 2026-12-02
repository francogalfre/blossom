import AppKit

public enum Pasteboard {
  @MainActor
  public static func copy(_ text: String) {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
  }
}
