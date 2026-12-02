import Bridge
import SwiftUI

struct ProjectUrgencyView: View {
  let summary: ProjectSummary

  var body: some View {
    switch summary.badge {
    case nil:
      if let stage = summary.stage {
        Text(verbatim: ProjectWords.state(of: summary))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .rollingDigits(Double(stage.position))
      }
    case .needsYou:
      ChipView(
        label: "Needs you",
        color: ThemeColors.needsYou,
        border: ThemeColors.needsYouChipBorder
      )
    case .failed:
      ChipView(
        verbatim: ProjectWords.state(of: summary),
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
      .rollingDigits(Double(summary.failedCount))
    case .done:
      ChipView(label: "Done", color: ThemeColors.done, border: ThemeColors.doneChipBorder)
    }
  }
}
