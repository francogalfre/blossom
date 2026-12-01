import Bridge
import SwiftUI

struct PluginRowsView: View {
  let rows: [PluginRow]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
        HStack(spacing: ThemeSpacing.rowItem) {
          VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
            Text(verbatim: row.title)
              .font(ThemeTypography.body)
              .foregroundStyle(ThemeColors.text)
            if let subtitle = row.subtitle {
              Text(verbatim: subtitle)
                .font(ThemeTypography.caption)
                .foregroundStyle(ThemeColors.textSecondary)
            }
          }
          .lineLimit(1)
          Spacer(minLength: ThemeSpacing.rowItem)
          if let value = row.value {
            Text(verbatim: value)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textSecondary)
              .lineLimit(1)
          }
        }
        .frame(height: row.subtitle == nil ? ThemeSizes.row : ThemeSizes.tallRow)
        .accessibilityElement(children: .combine)
      }
    }
  }
}
