import Bridge
import SwiftUI

struct AdapterTroubleView: View {
  let failure: AdapterFailure

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      switch failure {
      case .refused(let displayName, let detail):
        Text("\(displayName) was not installed: it is not what the catalog says it is.")
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
        Text(verbatim: detail)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .lineLimit(ThemeSizes.pluginDetailLineLimit)
          .fixedSize(horizontal: false, vertical: true)
      case .didNotStart(let displayName, let version, let reason, let previous):
        if let previous {
          Text("\(displayName) \(version) did not start, so Blossom went back to \(previous).")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        } else {
          Text("\(displayName) \(version) did not start, so Blossom removed it.")
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
        Text(reason.sentence)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.stoppedVertical)
    .background(
      ThemeWindowColors.controlFill,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
    .accessibilityElement(children: .combine)
  }
}
