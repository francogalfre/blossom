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
    showsWhatSessionsChanged: true,
    peekGrouping: .agent
  )

  @Test func aClickOnTheButtonChecksForUpdatesWhenTheCoreAllowsIt() async throws {
    let clicks = try await clickDownTheTrailingEdge(
      showing: .allowed(checksAutomatically: false)
    ) { $0.checks > 0 }

    #expect(clicks.checks == 1)
    #expect(clicks.sentBeforeTheFirstCheck.isEmpty)
  }

  @Test func whereTheAppCannotBeReplacedTheSentenceTakesThePlaceOfTheButton() async throws {
    let clicks = try await clickDownTheTrailingEdge(
      showing: .refused(refusal: .translocated)
    ) { $0.sent.contains(.changePreference(change: .checksForUpdates(checksForUpdates: true))) }

    #expect(clicks.checks == 0)
    #expect(
      clicks.sent.contains(.changePreference(change: .checksForUpdates(checksForUpdates: true))))
  }

  private func clickDownTheTrailingEdge(
    showing updates: Updates, until isDone: (Clicks) -> Bool
  ) async throws -> Clicks {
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
    let size = ThemeSizes.settingsWindow
    try await Eventually.click(
      in: window, within: { CGRect(x: 0, y: 0, width: size.width, height: size.height / 2) },
      along: {
        Eventually.down(
          size.width - ThemeSpacing.paneEdge - ThemeSpacing.rowEdge
            - ThemeSizes.switchTrack.width / 2, of: $0)
      },
      until: { isDone(clicks) }
    )
    return clicks
  }

  private struct Clicks {
    var checks = 0
    var sent: [Intent] = []
    var sentBeforeTheFirstCheck: [Intent] = []
  }
}
