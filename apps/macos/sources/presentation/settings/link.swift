import SwiftUI

struct SettingsLinkLabel: View {
  let title: LocalizedStringKey

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.chip, style: .continuous)

    Text(title)
      .font(ThemeTypography.body)
      .foregroundStyle(ThemeWindowColors.textSecondary)
      .underline()
      .fixedSize()
      .contentShape(shape)
      .modifier(FocusRing(outline: shape))
  }
}
