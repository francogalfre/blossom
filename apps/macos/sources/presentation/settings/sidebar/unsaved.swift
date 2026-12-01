import SwiftUI

struct UnsavedNoticeView: View {
  private static let sentence: LocalizedStringResource =
    "Blossom could not save to its configuration file. What you change lasts until it quits."

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.sidebarCaption) {
      ChipView(
        label: "Not saved",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
      Text(Self.sentence)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .fixedSize(horizontal: false, vertical: true)
    }
    .padding(.horizontal, ThemeSpacing.sidebarItemEdge)
    .accessibilityElement(children: .combine)
    .onAppear {
      AccessibilityNotification.Announcement(String(localized: Self.sentence)).post()
    }
  }
}
