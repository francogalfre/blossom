import Bridge
import Foundation
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct PluginBlockTests {
  private static let statuses: [StageStatus] = [.pending, .working, .completed, .failed, .skipped]
  private static let link = PluginLink(
    label: "The latest release", address: "https://github.com/openai/codex/releases/latest")
  private static let panel = PluginPanel(
    pluginIdentifier: "releases",
    tile: PluginTile(displayName: "Releases", initials: "R", logo: nil),
    content: .shown(
      panel: PluginPanelDescription(
        title: "Releases",
        subtitle: nil,
        blocks: [
          .links(links: [link]),
          .rows(rows: [PluginRow(title: "Codex", subtitle: nil, value: nil, status: .completed)]),
          .buttons(buttons: [PluginButton(label: "Refresh", commandIdentifier: "refresh")]),
        ]
      )
    ),
    hasOpenedByItself: true
  )

  @Test func noStateAPluginCanNameIsTheOneOfARequest() {
    for status in Self.statuses {
      #expect(StageIconView.badge(of: status) != .needsYou)
      #expect(StageIconView.words(of: status) != StatusIconView.words(of: .needsYou))
    }
  }

  @Test func noControlOfAPluginIsTheLightButtonOfARequest() {
    #expect(PluginButtonView.fill != ThemeColors.primaryFill)
    #expect(PluginLinkView.fill != ThemeColors.primaryFill)
    #expect(PluginButtonView.fill == ThemeColors.raised)
    #expect(PluginLinkView.fill == ThemeColors.raised)
  }

  @Test func aRowSaysItsStateByNameBeforeItsWords() {
    let failed = PluginRow(title: "Lint", subtitle: "eslint", value: "12s", status: .failed)
    let waiting = PluginRow(title: "Deploy", subtitle: nil, value: nil, status: .pending)
    let plain = PluginRow(title: "Notes", subtitle: nil, value: "3", status: nil)

    #expect(PluginRowsView.spoken(failed) == "Failed, Lint, eslint, 12s")
    #expect(PluginRowsView.spoken(waiting) == "Waiting, Deploy")
    #expect(PluginRowsView.spoken(plain) == "Notes, 3")
  }

  @Test func aMeterSaysItsPercentOrThatItsAmountIsNotKnown() {
    let used = PluginMeter(label: "Requests", value: "4200 of 5000", fraction: 0.84)
    let unknown = PluginMeter(label: "Copying", value: nil, fraction: nil)
    let empty = PluginMeter(label: "Today", value: nil, fraction: 0)

    let percent = FloatingPointFormatStyle<Double>.Percent.percent.precision(.fractionLength(0))
    #expect(PluginMetersView.spokenValue(of: used) == "4200 of 5000, \(0.84.formatted(percent))")
    #expect(PluginMetersView.spokenValue(of: unknown) == "In progress")
    #expect(PluginMetersView.spokenValue(of: empty) == 0.0.formatted(percent))
  }

  @Test func theArrowsMoveThroughButtonsAndLinksInTheirOrder() {
    guard case .shown(let description) = Self.panel.content else {
      Issue.record("the panel is not shown")
      return
    }

    let controls = PluginControl.controls(of: description.blocks)

    #expect(
      controls == [
        .link(Self.link),
        .button(PluginButton(label: "Refresh", commandIdentifier: "refresh")),
      ])
    #expect(PluginControl.runs(controls))
    #expect(!PluginControl.runs([.link(Self.link)]))
  }

  @Test func aLinkOpensOnlyWhenItsSubjectMayAnswerAndSendsNothingToTheCore() {
    var asked: [String] = []
    var sent: [Intent] = []
    var opened: [URL] = []
    var mayAnswer = false
    let model = NotchModel(
      isArmed: { _ in true },
      canAnswer: { subject in
        asked.append(subject)
        return mayAnswer
      },
      canBeChosen: { _ in false },
      send: { sent.append($0) },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )

    model.open(Self.link, in: Self.panel) { opened.append($0) }
    mayAnswer = true
    model.open(Self.link, in: Self.panel) { opened.append($0) }

    #expect(asked == ["plugin releases", "plugin releases"])
    #expect(opened.map(\.absoluteString) == [Self.link.address])
    #expect(sent.isEmpty)
  }
}
