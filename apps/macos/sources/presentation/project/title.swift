import Bridge
import SwiftUI

struct ProjectTitleView: View {
  let summary: ProjectSummary

  var body: some View {
    HStack(spacing: ThemeSpacing.rowBranch) {
      Text(verbatim: summary.project.name)
        .foregroundStyle(ThemeColors.text)
        .layoutPriority(1)
      Text(verbatim: ProjectWords.count(of: summary))
        .foregroundStyle(ThemeColors.textSecondary)
        .rollingDigits(Double(summary.sessionCount))
      Image(systemName: summary.isOpen ? ThemeSymbols.openProject : ThemeSymbols.closedProject)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textTertiary)
    }
    .font(ThemeTypography.body)
    .lineLimit(1)
  }
}
