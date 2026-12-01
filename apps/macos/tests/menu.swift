import AppKit
import Testing

@testable import Platform

@MainActor
struct ApplicationMenuTests {
  @Test func commandCommaOpensTheSettings() {
    var openings = 0
    let menu = menu { openings += 1 }

    let wasHandled = menu.performKeyEquivalent(with: press(",", with: .command))

    #expect(wasHandled)
    #expect(openings == 1)
  }

  @Test func aCommaWithoutCommandOpensNothing() {
    var openings = 0
    let menu = menu { openings += 1 }

    let wasHandled = menu.performKeyEquivalent(with: press(",", with: []))

    #expect(!wasHandled)
    #expect(openings == 0)
  }

  @Test func closingIsOfferedToAWindowThatCanClose() throws {
    let close = try #require(menu {}.items.last?.submenu?.items.first)
    let settingsWindow = SettingsWindow(title: "Blossom Settings", size: .zero)
    let notchPanel = NotchPanel(
      armingDwell: 0,
      answerPause: 0,
      restDelay: 0,
      leaveDelay: 0
    ) { _ in }

    #expect(close.keyEquivalent == "w")
    #expect(settingsWindow.validateMenuItem(close))
    #expect(!notchPanel.validateMenuItem(close))
  }

  private func menu(openSettings: @escaping () -> Void) -> ApplicationMenu {
    _ = NSApplication.shared
    return ApplicationMenu(
      settingsTitle: "Settings…",
      windowTitle: "Window",
      closeTitle: "Close Window",
      openSettings: openSettings
    )
  }

  private func press(_ key: String, with modifiers: NSEvent.ModifierFlags) -> NSEvent {
    NSEvent.keyEvent(
      with: .keyDown,
      location: .zero,
      modifierFlags: modifiers,
      timestamp: 0,
      windowNumber: 0,
      context: nil,
      characters: key,
      charactersIgnoringModifiers: key,
      isARepeat: false,
      keyCode: 0
    )!
  }
}
