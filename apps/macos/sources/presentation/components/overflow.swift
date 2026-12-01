import SwiftUI

struct OverflowView: View {
  let count: Int

  var body: some View {
    Text("+\(count)")
      .font(ThemeTypography.label)
      .foregroundStyle(ThemeColors.textSecondary)
      .accessibilityLabel(Text("\(count) more agents"))
  }
}
