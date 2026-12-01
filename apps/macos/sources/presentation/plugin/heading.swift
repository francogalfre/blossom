import Bridge
import SwiftUI

struct PluginHeadingView: View {
  let tile: PluginTile
  let title: Text
  let subtitle: Text?

  var body: some View {
    HStack(spacing: ThemeSpacing.headerItem) {
      PluginTileView(tile: tile, size: .header)
        .accessibilityHidden(true)
      VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
        title
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
        if let subtitle {
          subtitle
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
        }
      }
      .lineLimit(1)
      Spacer(minLength: 0)
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }
}
