import Bridge
import SwiftUI

struct PluginMetersView: View {
  let meters: [PluginMeter]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      ForEach(Array(meters.enumerated()), id: \.offset) { _, meter in
        VStack(alignment: .leading, spacing: ThemeSpacing.meterBar) {
          HStack(spacing: ThemeSpacing.rowItem) {
            Text(verbatim: meter.label)
              .font(ThemeTypography.body)
              .foregroundStyle(ThemeColors.text)
              .lineLimit(1)
            Spacer(minLength: ThemeSpacing.rowItem)
            if let value = meter.value {
              Text(verbatim: value)
                .font(ThemeTypography.caption)
                .foregroundStyle(ThemeColors.textSecondary)
                .lineLimit(1)
                .rollingDigits(value)
            }
          }
          bar(filling: meter.fraction)
        }
        .frame(height: ThemeSizes.row)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: meter.label))
        .accessibilityValue(Text(verbatim: Self.spokenValue(of: meter)))
      }
    }
  }

  static func spokenValue(of meter: PluginMeter) -> String {
    let amount =
      meter.fraction.map { $0.formatted(.percent.precision(.fractionLength(0))) }
      ?? String(localized: "In progress")
    return [meter.value, amount].compactMap { $0 }.joined(separator: ", ")
  }

  private func bar(filling fraction: Double?) -> some View {
    Canvas { context, size in
      let radius = min(ThemeRadii.stageSegment, size.height / 2)
      let track = CGRect(origin: .zero, size: size)
      context.fill(
        Path(roundedRect: track, cornerRadius: radius, style: .continuous),
        with: .color(fraction == nil ? ThemeColors.stageWorking : ThemeColors.stageWaiting)
      )
      if let fraction, fraction > 0 {
        let done = CGRect(x: 0, y: 0, width: size.width * fraction, height: size.height)
        context.fill(
          Path(
            roundedRect: done,
            cornerRadius: min(radius, done.width / 2),
            style: .continuous
          ),
          with: .color(ThemeColors.stageFinished)
        )
      }
    }
    .frame(height: ThemeSizes.stageSegment.height)
  }
}
