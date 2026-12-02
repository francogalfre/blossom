import Bridge
import SwiftUI

struct PluginPanelView: View {
  let model: NotchModel
  let panel: PluginPanel
  @Environment(\.openURL) private var openURL
  @State private var selection: Int?
  @State private var blocksHeight: CGFloat = 0

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        heading
        if case .shown(let description) = panel.content, !description.blocks.isEmpty {
          if blocksHeight > ThemeSizes.pluginBlocksLimit {
            ScrollViewReader { list in
              ScrollView {
                blocks(of: description)
              }
              .frame(height: ThemeSizes.pluginBlocksLimit)
              .onChange(of: selection) { _, selection in
                if let selection {
                  list.scrollTo(Self.controlIdentifier(selection))
                }
              }
            }
          } else {
            blocks(of: description)
          }
        }
        if panel.content == .unavailable {
          Text("It did not answer. Blossom asks it again the next time you open this panel.")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      FooterHintView(hint: "Described by a plugin") {
        if !controls.isEmpty {
          KeycapView(key: "↑↓", isOnPrimary: false)
          Text("move")
          KeycapView(key: "↩", isOnPrimary: false)
          if PluginControl.runs(controls) {
            Text("run")
          } else {
            Text("open")
          }
        }
        Button {
          model.closePluginPanel()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "esc", isOnPrimary: false)
            Text("close")
          }
          .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
      }
    }
    .background {
      keys
    }
    .onChange(of: panel.content) {
      selection = nil
    }
  }

  @ViewBuilder private var heading: some View {
    switch panel.content {
    case .shown(let description):
      PluginHeadingView(
        tile: panel.tile,
        title: Text(verbatim: description.title),
        subtitle: description.subtitle.map { Text(verbatim: $0) }
      )
    case .loading:
      PluginHeadingView(
        tile: panel.tile,
        title: Text(verbatim: panel.tile.displayName),
        subtitle: Text("Loading")
      )
    case .unavailable:
      PluginHeadingView(
        tile: panel.tile,
        title: Text(verbatim: panel.tile.displayName),
        subtitle: Text("Unavailable")
      )
    }
  }

  private func blocks(of description: PluginPanelDescription) -> some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
      ForEach(Array(description.blocks.enumerated()), id: \.offset) { index, block in
        switch block {
        case .rows(let rows):
          PluginRowsView(rows: rows)
        case .chips(let labels):
          FlowLayout(spacing: ThemeSpacing.chipItem) {
            ForEach(Array(labels.enumerated()), id: \.offset) { _, label in
              ChipView(
                verbatim: label,
                color: ThemeColors.textSecondary,
                border: ThemeColors.hairline
              )
            }
          }
        case .code(let text):
          CodeView(code: text, font: ThemeTypography.code, tallest: ThemeSizes.pluginCodeLimit)
        case .buttons(let blockButtons):
          let first = firstControl(ofBlock: index, in: description)
          FlowLayout(spacing: ThemeSpacing.answer) {
            ForEach(Array(blockButtons.enumerated()), id: \.offset) { offset, button in
              PluginButtonView(
                button: button,
                accent: selection == first + offset ? model.accent : nil
              ) {
                model.press(button, in: panel)
              }
              .id(Self.controlIdentifier(first + offset))
            }
          }
        case .meters(let meters):
          PluginMetersView(meters: meters)
        case .timers(let timers):
          PluginTimersView(timers: timers)
        case .links(let links):
          let first = firstControl(ofBlock: index, in: description)
          VStack(alignment: .leading, spacing: ThemeSpacing.answer) {
            ForEach(Array(links.enumerated()), id: \.offset) { offset, link in
              PluginLinkView(
                link: link,
                accent: selection == first + offset ? model.accent : nil
              ) {
                open(link)
              }
              .id(Self.controlIdentifier(first + offset))
            }
          }
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .fixedSize(horizontal: false, vertical: true)
    .onGeometryChange(for: CGFloat.self) { geometry in
      geometry.size.height
    } action: { height in
      blocksHeight = height
    }
  }

  private var controls: [PluginControl] {
    guard case .shown(let description) = panel.content else { return [] }
    return PluginControl.controls(of: description.blocks)
  }

  private func firstControl(ofBlock index: Int, in description: PluginPanelDescription) -> Int {
    PluginControl.controls(of: Array(description.blocks.prefix(index))).count
  }

  private func open(_ link: PluginLink) {
    model.open(link, in: panel) { openURL($0) }
  }

  private func run(_ control: PluginControl) {
    switch control {
    case .button(let button): model.press(button, in: panel)
    case .link(let link): open(link)
    }
  }

  private var keys: some View {
    Group {
      if !controls.isEmpty {
        Button("Select the next button") {
          select(by: 1)
        }
        .keyboardShortcut(.downArrow, modifiers: [])
        Button("Select the previous button") {
          select(by: -1)
        }
        .keyboardShortcut(.upArrow, modifiers: [])
        Button("Run the selected button") {
          if let selection, controls.indices.contains(selection) {
            run(controls[selection])
          }
        }
        .keyboardShortcut(.return, modifiers: [])
      }
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }

  private static func controlIdentifier(_ index: Int) -> String {
    "control \(index)"
  }

  private func select(by step: Int) {
    let next = selection.map { $0 + step } ?? 0
    selection = min(max(next, 0), controls.count - 1)
  }
}
