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
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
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
        .accessibilityHidden(true)
    } else if let symbol {
      Image(systemName: symbol)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .frame(width: ThemeSizes.tile, height: ThemeSizes.tile)
        .accessibilityHidden(true)
    }
  }

  private var label: Text {
    switch result.command {
    case .showRequest: Text(verbatim: result.title ?? "")
    case .openSession: result.title.map { Text(verbatim: $0) } ?? Text("Untitled session")
    case .askPlugin: Text(verbatim: result.title ?? "")
    case .openPluginPanel: Text("Open its panel")
    case .dismissFinishedSessions: Text("Dismiss finished sessions")
    case .openSettings: Text("Settings")
    case .hideUntilNeeded: Text("Hide until something needs you")
    case .quit: Text("Quit Blossom")
    }
  }

  private var symbol: String? {
    switch result.command {
    case .showRequest, .openSession, .askPlugin, .openPluginPanel: nil
    case .openSettings: ThemeSymbols.general
    case .dismissFinishedSessions: ThemeSymbols.dismissal
    case .hideUntilNeeded: ThemeSymbols.hiding
    case .quit: ThemeSymbols.quitting
    }
  }

  @ViewBuilder private var trailing: some View {
    if let count = result.count {
      Text("\(Int(count))")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
    } else if result.command == .openSettings {
      KeycapView(key: "⌘,", isOnPrimary: false)
    } else if result.isOn {
      Image(systemName: ThemeSymbols.check)
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.text)
        .accessibilityLabel(Text("On"))
    }
  }
}
