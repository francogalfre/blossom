import AppKit
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct SettingsWindowTests {
  private let size = CGSize(width: 880, height: 560)

  @Test func itCanTakeTheKeyboard() {
    let window = SettingsWindow(title: "Blossom Settings", size: size)

    #expect(window.canBecomeKey)
  }

  @Test func itIsBuiltClosedAndCannotBeResizedOrMinimized() {
    let window = SettingsWindow(title: "Blossom Settings", size: size)

    #expect(!window.isVisible)
    #expect(window.styleMask.isDisjoint(with: [.resizable, .miniaturizable]))
    #expect(window.title == "Blossom Settings")
  }

  @Test func itKeepsTheSizeOfTheDesignOnceItShowsTheSettings() {
    let window = SettingsWindow(title: "Blossom Settings", size: ThemeSizes.settingsWindow)

    window.show(
      SettingsView(
        model: SettingsModel(
          version: "0.1.0",
          send: { _ in },
          record: { _ in },
          revealConfiguration: {},
          pickPlugin: { _ in },
          keepCredential: { _, _, _ in },
          pickFolder: { _ in }
        )
      )
    )
    window.layoutIfNeeded()

    #expect(window.frame.size == size)
    #expect(window.contentView?.frame.size == size)
  }
}
