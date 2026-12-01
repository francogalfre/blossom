import Bridge
import SwiftUI

struct PluginPanelView: View {
  let model: NotchModel
  let panel: PluginPanel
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
                  list.scrollTo(Self.buttonIdentifier(selection))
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
        if !buttons.isEmpty {
          KeycapView(key: "↑↓", isOnPrimary: false)
          Text("move")
          KeycapView(key: "↩", isOnPrimary: false)
          Text("run")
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
        .keyboardShortcut(.cancelAction)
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
          let first = firstButton(ofBlock: index, in: description)
          FlowLayout(spacing: ThemeSpacing.answer) {
            ForEach(Array(blockButtons.enumerated()), id: \.offset) { offset, button in
              PluginButtonView(
                button: button,
                accent: selection == first + offset ? model.accent : nil
              ) {
                model.press(button, in: panel)
              }
              .id(Self.buttonIdentifier(first + offset))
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

  private var buttons: [PluginButton] {
    guard case .shown(let description) = panel.content else { return [] }
    return description.blocks.flatMap { block -> [PluginButton] in
      if case .buttons(let buttons) = block { return buttons }
      return []
    }
  }

  private func firstButton(ofBlock index: Int, in description: PluginPanelDescription) -> Int {
    description.blocks.prefix(index).reduce(0) { count, block in
      if case .buttons(let buttons) = block { return count + buttons.count }
      return count
    }
  }

  private var keys: some View {
    Group {
      if !buttons.isEmpty {
        Button("Select the next button") {
          select(by: 1)
        }
        .keyboardShortcut(.downArrow, modifiers: [])
        Button("Select the previous button") {
          select(by: -1)
        }
        .keyboardShortcut(.upArrow, modifiers: [])
        Button("Run the selected button") {
          if let selection, buttons.indices.contains(selection) {
            model.press(buttons[selection], in: panel)
          }
        }
        .keyboardShortcut(.return, modifiers: [])
      }
    }
    .buttonStyle(.plain)
    .opacity(ThemeOpacity.hidden)
    .accessibilityHidden(true)
  }

  private static func buttonIdentifier(_ index: Int) -> String {
    "button \(index)"
  }

  private func select(by step: Int) {
    let next = selection.map { $0 + step } ?? 0
    selection = min(max(next, 0), buttons.count - 1)
  }
}
