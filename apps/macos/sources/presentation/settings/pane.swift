import SwiftUI

struct SettingsPaneView<Groups: View>: View {
  let title: LocalizedStringKey
  @ViewBuilder let groups: Groups

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.paneBlock) {
      Text(title)
        .font(ThemeTypography.windowTitle)
        .foregroundStyle(ThemeWindowColors.text)
        .accessibilityAddTraits(.isHeader)
      groups
    }
    .padding(.top, ThemeSpacing.paneTop)
    .padding(.horizontal, ThemeSpacing.paneEdge)
    .padding(.bottom, ThemeSpacing.paneBottom)
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
  }
}
