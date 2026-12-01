import SwiftUI

struct SettingsPaneView: View {
  let title: LocalizedStringKey

  var body: some View {
    Text(title)
      .font(ThemeTypography.windowTitle)
      .foregroundStyle(ThemeWindowColors.text)
      .accessibilityAddTraits(.isHeader)
      .padding(.top, ThemeSpacing.paneTop)
      .padding(.horizontal, ThemeSpacing.paneEdge)
      .padding(.bottom, ThemeSpacing.paneBottom)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}
