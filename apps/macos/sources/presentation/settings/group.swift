import SwiftUI

struct SettingsGroupView<Rows: View>: View {
  let caption: LocalizedStringKey
  @ViewBuilder let rows: Rows

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.container, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.groupCaption) {
      Text(caption)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .accessibilityAddTraits(.isHeader)
      VStack(spacing: 0) {
        rows
      }
      .background(ThemeWindowColors.container, in: shape)
      .overlay(shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline))
    }
  }
}
