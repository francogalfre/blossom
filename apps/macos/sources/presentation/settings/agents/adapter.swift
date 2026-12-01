import Bridge
import SwiftUI

struct AdapterRowView: View {
  let model: SettingsModel
  let adapter: Adapter

  var body: some View {
    VStack(spacing: 0) {
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        tile
          .accessibilityHidden(true)
        HStack(spacing: ThemeSpacing.adapterRowItem) {
          VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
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
          AdapterActivityView(activity: adapter.activity)
        }
        .accessibilityElement(children: .combine)
        if adapter.canBeRemoved {
          WindowButtonView(title: "Remove", isPrimary: false) {
            model.removeAdapter(adapter)
          }
          .accessibilityLabel("Remove \(adapter.name)")
          .accessibilityHint(Text(verbatim: adapter.commandLine))
        }
        SwitchView(
          label: Text(verbatim: "\(adapter.name), \(adapter.commandLine)"),
          isOn: Binding(
            get: { adapter.isOn },
            set: { model.switchAdapter(adapter, isOn: $0) }
          )
        )
      }
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .frame(height: ThemeSizes.adapterRow)
      if case .stopped(let reason) = adapter.activity {
        StoppedAdapterView(name: adapter.name, reason: reason) {
          model.restartAdapter(adapter)
        }
        .padding(.horizontal, ThemeSpacing.rowEdge)
        .padding(.bottom, ThemeSpacing.rowEdge)
      }
    }
  }

  @ViewBuilder private var tile: some View {
    if let tile = adapter.tile {
      TileView(tile: tile, size: .settings)
        .opacity(adapter.isOn ? ThemeOpacity.shown : ThemeOpacity.disabled)
    } else {
      RoundedRectangle(cornerRadius: TileSize.settings.radius, style: .continuous)
        .strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        .frame(width: TileSize.settings.side, height: TileSize.settings.side)
    }
  }
}
