import SwiftUI

struct AdapterStateView: View {
  let label: LocalizedStringKey
  var color = AnyShapeStyle(ThemeWindowColors.textSecondary)

  var body: some View {
    Text(label)
      .font(ThemeTypography.caption)
      .foregroundStyle(color)
      .fixedSize()
  }
}
