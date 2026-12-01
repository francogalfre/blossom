import Bridge
import SwiftUI

struct AgentRowView: View {
  let model: SettingsModel
  let adapter: Adapter

  var body: some View {
    VStack(spacing: 0) {
      HStack(spacing: ThemeSpacing.rowEdge) {
        tile
          .opacity(isOff ? ThemeOpacity.disabled : ThemeOpacity.shown)
        VStack(alignment: .leading, spacing: ThemeSpacing.agentLine) {
          Text(verbatim: adapter.name)
            .font(ThemeTypography.rowTitle)
            .foregroundStyle(ThemeWindowColors.text)
          Text(verbatim: adapter.commandLine)
            .font(ThemeTypography.code)
            .foregroundStyle(ThemeWindowColors.textTertiary)
            .truncationMode(.middle)
        }
        .lineLimit(1)
        Spacer(minLength: 0)
        AgentActivityView(activity: adapter.activity)
        if isOff {
          WindowButtonView(title: "Remove", isPrimary: false) {
            model.removeAdapter(adapter)
          }
          .accessibilityLabel("Remove \(adapter.name)")
        }
        SwitchView(
          label: Text(verbatim: adapter.name),
          isOn: Binding(
            get: { !isOff },
            set: { model.switchAdapter(adapter, isOn: $0) }
          )
        )
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.agentRow)
      if case .stopped(let reason) = adapter.activity {
        StoppedAgentView(name: adapter.name, reason: reason) {
          model.restartAdapter(adapter)
        }
        .padding(.horizontal, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
      }
    }
  }

  private var isOff: Bool {
    adapter.activity == .off
  }

  @ViewBuilder private var tile: some View {
    if let tile = adapter.tile {
      TileView(tile: tile, size: .settings)
    } else {
      RoundedRectangle(cornerRadius: TileSize.settings.radius, style: .continuous)
        .strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        .frame(width: TileSize.settings.side, height: TileSize.settings.side)
        .accessibilityHidden(true)
    }
  }
}
