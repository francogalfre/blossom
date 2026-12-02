import Bridge
import SwiftUI

struct PluginConditionView: View {
  let plugin: Plugin

  var body: some View {
    switch plugin.status {
    case .loaded where plugin.revocation != nil:
      ChipView(
        label: "Withdrawn",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
    case .failed:
      ChipView(
        label: "Failed",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
    case .loading:
      label("Loading", in: ThemeWindowColors.textSecondary)
    case .loaded where !plugin.isEnabled:
      label("Off", in: ThemeWindowColors.textTertiary)
    case .loaded where plugin.unavailability != nil:
      label("Unavailable", in: ThemeWindowColors.textSecondary)
    case .loaded:
      EmptyView()
    }
  }

  private func label(_ text: LocalizedStringKey, in color: some ShapeStyle) -> some View {
    Text(text)
      .font(ThemeTypography.caption)
      .foregroundStyle(color)
      .fixedSize()
  }
}
