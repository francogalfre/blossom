import SwiftUI

struct OverflowView: View {
  let count: Int
  let label: LocalizedStringResource

  var body: some View {
    Text("+\(count)")
      .font(ThemeTypography.label)
      .foregroundStyle(ThemeColors.textSecondary)
      .rollingDigits(Double(count))
      .accessibilityLabel(Text(label))
  }
}
