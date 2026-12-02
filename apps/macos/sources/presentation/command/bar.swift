import Bridge
import SwiftUI

struct CommandBarView: View {
  let model: NotchModel
  let bar: CommandBar
  @State private var resultsHeight: CGFloat = 0

  var body: some View {
    VStack(spacing: 0) {
      query
      if bar.groups.isEmpty {
        Text("Nothing matches")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.textTertiary)
          .frame(maxWidth: .infinity, alignment: .leading)
          .padding(.horizontal, ThemeSpacing.panelEdge)
          .frame(height: ThemeSizes.row)
      } else {
        results
      }
      FooterHintView(hint: "Opened with the global shortcut") {
        KeycapView(key: "↑↓", isOnPrimary: false)
        Text("move")
        KeycapView(key: "esc", isOnPrimary: false)
        Text("close")
      }
    }
  }

  private var query: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      Image(systemName: ThemeSymbols.search)
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      LineFieldView(
        text: bar.query,
        placeholder: String(localized: "Search"),
        label: String(localized: "Search commands"),
        font: ThemeTypography.query,
        change: { model.search($0) },
        selectNext: { model.selectNextCommand() },
        selectPrevious: { model.selectPreviousCommand() },
        submit: { model.runSelectedCommand() },
        close: { model.closeCommandBar() }
      )
    }
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .frame(height: ThemeSizes.commandInput)
    .overlay(alignment: .bottom) {
      HairlineView()
    }
  }

  private var results: some View {
    ScrollViewReader { list in
      ScrollView {
        VStack(alignment: .leading, spacing: ThemeSpacing.listGroup) {
          ForEach(bar.groups, id: \.kind) { group in
            CommandResultsView(model: model, group: group)
          }
        }
        .padding(.vertical, ThemeSpacing.listVertical)
        .padding(.horizontal, ThemeSpacing.listHorizontal)
        .onGeometryChange(for: CGFloat.self) { geometry in
          geometry.size.height
        } action: { height in
          resultsHeight = height
        }
      }
      .scrollBounceBehavior(.basedOnSize)
      .frame(height: min(resultsHeight, ThemeSizes.commandListLimit))
      .onChange(of: selectedCommand, initial: true) { _, command in
        if let command {
          list.scrollTo(command)
        }
      }
      .onChange(of: selectedCommand) { _, command in
        for group in bar.groups {
          if let command, let selected = group.results.first(where: { $0.command == command }) {
            SpokenAnnouncement.say(SpokenSelection.sentence(of: selected, in: group))
          }
        }
      }
    }
  }

  private var selectedCommand: Command? {
    bar.groups.flatMap(\.results).first(where: \.isSelected)?.command
  }
}
