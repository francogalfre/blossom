import Bridge
import SwiftUI

struct StageRowView: View {
  let stage: Stage
  let isCurrent: Bool

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      StageIconView(status: stage.status)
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

  @ViewBuilder private var state: some View {
    switch stage.status {
    case .pending: Text("waiting")
    case .skipped: Text("skipped")
    case .working, .completed, .failed: EmptyView()
    }
  }
}
