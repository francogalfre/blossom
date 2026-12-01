import SwiftUI

struct UnsavedNoticeView: View {
  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.sidebarCaption) {
      ChipView(
        label: "Not saved",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
      Text("Blossom could not write its configuration file. What you change lasts until it quits.")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .fixedSize(horizontal: false, vertical: true)
    }
    .padding(.horizontal, ThemeSpacing.sidebarItemEdge)
    .accessibilityElement(children: .combine)
  }
}
