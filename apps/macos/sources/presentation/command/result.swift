import Bridge
import SwiftUI

struct CommandResultView: View {
  let result: CommandResult
  let pluginTile: PluginTile?
  let accent: Accent
  let run: () -> Void
  @State private var isUnderThePointer = false

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    Button(action: run) {
      HStack(spacing: ThemeSpacing.rowItem) {
        leading
        label
        Spacer(minLength: ThemeSpacing.rowItem)
        trailing
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: ThemeSizes.row)
      .background(
        isUnderThePointer || result.isSelected ? ThemeColors.raised : ThemeColors.notch,
        in: shape
      )
      .overlay {
        if result.isSelected {
          shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing)
        }
      }
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .onHover { isUnderThePointer = $0 }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(result.isSelected ? .isSelected : [])
  }

  @ViewBuilder private var leading: some View {
    if let agent = result.agent {
      TileView(tile: agent, size: .regular)
    } else if let pluginTile {
      PluginTileView(tile: pluginTile, size: .regular)
    } else if let symbol {
      Image(systemName: symbol)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .frame(width: ThemeSizes.tile, height: ThemeSizes.tile)
        .accessibilityHidden(true)
    }
  }

  static func words(of result: CommandResult) -> String {
    switch result.command {
    case .openInbox: String(localized: "Show what needs you")
    case .showRequest, .askPlugin: result.title ?? ""
    case .openSession: result.title ?? String(localized: "Untitled session")
    case .toggleProject: result.project.map { ProjectWords.spoken(of: $0) } ?? result.title ?? ""
    case .openPluginPanel: String(localized: "Open its panel")
    case .newSession: String(localized: "New session")
    case .dismissFinishedSessions: String(localized: "Dismiss finished sessions")
    case .openSettings: String(localized: "Settings")
    case .hideUntilNeeded: String(localized: "Hide until something needs you")
    case .quit: String(localized: "Quit Blossom")
    }
  }

  @ViewBuilder private var label: some View {
    if let summary = result.project {
      ProjectTitleView(summary: summary)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: ProjectWords.spoken(of: summary)))
    } else {
      HStack(spacing: ThemeSpacing.rowBranch) {
        Text(verbatim: Self.words(of: result))
          .foregroundStyle(ThemeColors.text)
          .layoutPriority(1)
        if let branch = result.branch {
          Text(verbatim: branch)
            .foregroundStyle(ThemeColors.textSecondary)
        }
      }
      .font(ThemeTypography.body)
      .lineLimit(1)
    }
  }

  private var symbol: String? {
    switch result.command {
    case .showRequest, .openSession, .toggleProject, .askPlugin, .openPluginPanel: nil
    case .openInbox: ThemeSymbols.inbox
    case .openSettings: ThemeSymbols.general
    case .newSession: ThemeSymbols.newSession
    case .dismissFinishedSessions: ThemeSymbols.dismissal
    case .hideUntilNeeded: ThemeSymbols.hiding
    case .quit: ThemeSymbols.quitting
    }
  }

  @ViewBuilder private var trailing: some View {
    if let summary = result.project {
      ProjectUrgencyView(summary: summary)
        .accessibilityHidden(true)
    } else if let badge = result.badge {
      OutcomeChipView(badge: badge)
    } else if let count = result.count {
      Text("\(Int(count))")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
    } else if result.isOn {
      Image(systemName: ThemeSymbols.check)
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.text)
        .accessibilityLabel(Text("On"))
    }
  }
}
