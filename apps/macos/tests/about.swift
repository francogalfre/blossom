import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct AboutPaneTests {
  private let preferences = Preferences(
    opensAtLogin: false,
    screen: .main,
    hidesInFullScreen: true,
    countsAppsThatFillTheScreen: false,
    hidesUntilNeeded: false,
    scheme: .light,
    accent: .sky,
    playsNeedsYouSound: true,
    playsFailedSound: false,
    playsDoneSound: true,
    playsHaptics: false,
    doneThreshold: .any,
    limitThreshold: .off,
    asksCommandLinesForLimits: false,
    commandShortcut: Shortcut(
      key: "Space",
      holdsCommand: false,
      holdsControl: false,
      holdsOption: true,
      holdsShift: false
    ),
    checksForUpdates: false,
    showsWhatRequestsWouldDo: true,
    peekGrouping: .agent
  )

  @Test func aClickOnTheButtonChecksForUpdatesWhenTheCoreAllowsIt() async throws {
    let clicks = try await clickDownTheTrailingEdge(showing: .allowed(checksAutomatically: false))

    #expect(clicks.checks == 1)
    #expect(clicks.sentBeforeTheFirstCheck.isEmpty)
  }

  @Test func whereTheAppCannotBeReplacedTheSentenceTakesThePlaceOfTheButton() async throws {
    let clicks = try await clickDownTheTrailingEdge(
      showing: .refused(refusal: .translocated))

    #expect(clicks.checks == 0)
    #expect(
      clicks.sent.contains(.changePreference(change: .checksForUpdates(checksForUpdates: true))))
  }

  private func clickDownTheTrailingEdge(showing updates: Updates) async throws -> Clicks {
    var clicks = Clicks()
    let model = SettingsModel(
      version: "0.1.0",
      send: { clicks.sent.append($0) },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {
        if clicks.checks == 0 {
          clicks.sentBeforeTheFirstCheck = clicks.sent
        }
        clicks.checks += 1
      }
    )
    model.section = .about
    model.show(preferences)
    model.show(updates: updates)
    let window = SettingsWindow(title: "Blossom Settings", size: ThemeSizes.settingsWindow)
    window.show(SettingsView(model: model))
    window.setFrameOrigin(.zero)
    window.orderBack(nil)
    defer { window.orderOut(nil) }
    try await Task.sleep(for: .milliseconds(300))

    let size = ThemeSizes.settingsWindow
    let column =
      size.width - ThemeSpacing.paneEdge - ThemeSpacing.rowEdge - ThemeSizes.switchTrack.width / 2
    var depth: CGFloat = 0
    while depth < size.height / 2 && clicks.checks == 0 {
      for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
        let press = try #require(
          NSEvent.mouseEvent(
            with: type,
            location: CGPoint(x: column, y: size.height - depth),
            modifierFlags: [],
            timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: window.windowNumber,
            context: nil,
            eventNumber: 0,
            clickCount: 1,
            pressure: 1
          )
        )
        window.sendEvent(press)
      }
      try await Task.sleep(for: .milliseconds(20))
      depth += 4
    }
    return clicks
  }

  private struct Clicks {
    var checks = 0
    var sent: [Intent] = []
    var sentBeforeTheFirstCheck: [Intent] = []
  }
}
