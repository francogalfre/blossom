import Bridge
import SwiftUI

struct PluginRowsView: View {
  let rows: [PluginRow]

  var body: some View {
    let hasStates = rows.contains { $0.status != nil }

    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      ForEach(Array(rows.enumerated()), id: \.offset) { _, row in
        HStack(spacing: ThemeSpacing.rowItem) {
          if let status = row.status {
            StageIconView(status: status)
          } else if hasStates {
            Color.clear
              .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
          }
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
              .rollingDigits(value)
          }
        }
        .frame(height: row.subtitle == nil ? ThemeSizes.row : ThemeSizes.tallRow)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: Self.spoken(row)))
      }
    }
  }

  static func spoken(_ row: PluginRow) -> String {
    [row.status.map(StageIconView.words(of:)), row.title, row.subtitle, row.value]
      .compactMap { $0 }
      .joined(separator: ", ")
  }
}
