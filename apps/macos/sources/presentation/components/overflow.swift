import SwiftUI

struct OverflowView: View {
  let count: Int

  var body: some View {
    Text("+\(count)")
      .font(ThemeTypography.overflowCount)
      .foregroundStyle(ThemeColors.earText)
      .accessibilityLabel(Text("\(count) more agents"))
  }
}
