import AppKit
import Testing

@testable import Platform

@MainActor
struct ApplicationMenuTests {
  @Test func commandCommaOpensTheSettings() {
    var openings = 0
    let menu = menu(openSettings: { openings += 1 })

    let wasHandled = menu.performKeyEquivalent(with: press(",", with: .command))

    #expect(wasHandled)
    #expect(openings == 1)
  }

  @Test func aCommaWithoutCommandOpensNothing() {
    var openings = 0
    let menu = menu(openSettings: { openings += 1 })

    let wasHandled = menu.performKeyEquivalent(with: press(",", with: []))

    #expect(!wasHandled)
    #expect(openings == 0)
  }

  @Test func commandQQuitsWhileItMay() {
    var quits = 0
    let menu = menu(canQuit: { true }, quit: { quits += 1 })

    let wasHandled = menu.performKeyEquivalent(with: press("q", with: .command))

    #expect(wasHandled)
    #expect(quits == 1)
  }

  @Test func commandQIsTakenAndDoesNothingWhileItMayNotQuit() {
    var mayQuit = false
    var quits = 0
    var openings = 0
    let menu = menu(openSettings: { openings += 1 }, canQuit: { mayQuit }, quit: { quits += 1 })

    let wasTaken = menu.performKeyEquivalent(with: press("q", with: .command))
    _ = menu.performKeyEquivalent(with: press(",", with: .command))

    #expect(wasTaken)
    #expect(quits == 0)
    #expect(openings == 1)

    mayQuit = true
    _ = menu.performKeyEquivalent(with: press("q", with: .command))

    #expect(quits == 1)
  }

  @Test func theItemIsDrawnOffWhileItMayNotQuit() throws {
    let menu = menu(canQuit: { false })
    let submenu = try #require(menu.items.first?.submenu)

    submenu.update()

    #expect(item(answeringTo: ",", in: submenu)?.isEnabled == true)
    #expect(item(answeringTo: "q", in: submenu)?.isEnabled == false)
  }

  @Test func closingIsOfferedToAWindowThatCanClose() throws {
    let window = try #require(menu().items.last?.submenu)
    let close = try #require(item(answeringTo: "w", in: window))
    let settingsWindow = SettingsWindow(title: "Blossom Settings", size: .zero)
    let notchPanel = NotchPanel(
      armingDwell: 0,
      answerPause: 0,
      restDelay: 0,
      leaveDelay: 0, swipeAxisLock: 4, swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }

    #expect(settingsWindow.validateMenuItem(close))
    #expect(!notchPanel.validateMenuItem(close))
  }

  private func menu(
    openSettings: @escaping () -> Void = {},
    canQuit: @escaping () -> Bool = { true },
    quit: @escaping () -> Void = {}
  ) -> ApplicationMenu {
    _ = NSApplication.shared
    return ApplicationMenu(
      settingsTitle: "Settings…",
      quitTitle: "Quit Blossom",
      windowTitle: "Window",
      closeTitle: "Close Window",
      openSettings: openSettings,
      canQuit: canQuit,
      quit: quit
    )
  }

  private func item(answeringTo key: String, in submenu: NSMenu) -> NSMenuItem? {
    submenu.items.first { $0.keyEquivalent == key }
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
