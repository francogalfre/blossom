import Bridge
import SwiftUI

struct StageRowView: View {
  let stage: Stage
  let isCurrent: Bool

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      icon
      Text(verbatim: stage.name)
        .font(ThemeTypography.body)
        .foregroundStyle(isCurrent ? ThemeColors.text : ThemeColors.textSecondary)
        .lineLimit(1)
      Spacer(minLength: ThemeSpacing.rowItem)
      state
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
    }
    .frame(height: ThemeSizes.stepRow)
    .accessibilityElement(children: .combine)
  }

  @ViewBuilder private var icon: some View {
    switch stage.status {
    case .working:
      StatusIconView(badge: nil, fraction: nil)
    case .completed:
      StatusIconView(badge: .done, fraction: nil)
    case .failed:
      StatusIconView(badge: .failed, fraction: nil)
    case .pending, .skipped:
      Circle()
        .fill(ThemeColors.textTertiary)
        .frame(width: ThemeSizes.stepDot, height: ThemeSizes.stepDot)
        .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
        .accessibilityHidden(true)
    }
  }

  @ViewBuilder private var state: some View {
    switch stage.status {
    case .pending: Text("waiting")
    case .skipped: Text("skipped")
    case .working, .completed, .failed: EmptyView()
    }
  }
}
