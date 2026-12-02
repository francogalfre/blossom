import Bridge
import SwiftUI

struct PluginTimersView: View {
  let timers: [PluginTimedRow]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      ForEach(Array(timers.enumerated()), id: \.offset) { _, row in
        TimerView(timer: row.timer) { reading in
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
            Text(verbatim: reading.clock)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textSecondary)
              .lineLimit(1)
              .rollingDigits(reading.count)
          }
          .frame(height: row.subtitle == nil ? ThemeSizes.row : ThemeSizes.tallRow)
          .accessibilityElement(children: .ignore)
          .accessibilityLabel(Text(verbatim: Self.spoken(row, reading: reading)))
        }
      }
    }
  }

  static func spoken(_ row: PluginTimedRow, reading: TimerReading) -> String {
    [row.title, row.subtitle, reading.spoken].compactMap { $0 }.joined(separator: ", ")
  }
}
