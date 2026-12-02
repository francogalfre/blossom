import SwiftUI

struct AlertToastView: View {
  let name: String
  let title: String
  let detail: String?

  var body: some View {
    VStack(spacing: ThemeSpacing.toastLine) {
      HStack(spacing: ThemeSpacing.chipItem) {
        Text(verbatim: name)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
        ChipView(label: "Plugin", color: ThemeColors.textSecondary, border: ThemeColors.hairline)
      }
      Text(verbatim: title)
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.text)
      if let detail {
        Text(verbatim: detail)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
  }
}
