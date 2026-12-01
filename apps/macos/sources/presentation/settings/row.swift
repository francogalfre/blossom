import SwiftUI

struct SettingsRowView<Control: View>: View {
  let label: LocalizedStringKey
  @ViewBuilder let control: Control

  var body: some View {
    HStack(spacing: 0) {
      Text(label)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.text)
        .lineLimit(1)
        .accessibilityHidden(true)
      Spacer(minLength: ThemeSpacing.rowEdge)
      control
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .frame(height: ThemeSizes.settingsRow)
  }
}
