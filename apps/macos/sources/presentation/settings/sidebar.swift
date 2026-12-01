import SwiftUI

struct SettingsSidebarView: View {
  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.sidebarSection) {
      HStack(spacing: ThemeSpacing.sidebarItemContent) {
        MarkShape()
          .fill(.tint)
          .frame(width: ThemeSizes.sidebarMark, height: ThemeSizes.sidebarMark)
          .accessibilityHidden(true)
        Text("Blossom")
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeWindowColors.text)
      }
      .padding(.horizontal, ThemeSpacing.sidebarItemEdge)

      VStack(alignment: .leading, spacing: ThemeSpacing.sidebarCaption) {
        Text("Preferences")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .padding(.horizontal, ThemeSpacing.sidebarItemEdge)
          .accessibilityAddTraits(.isHeader)
        SidebarItemView(title: "General", symbol: ThemeSymbols.general)
      }
    }
    .padding(.top, ThemeSpacing.sidebarTop)
    .padding(.horizontal, ThemeSpacing.sidebarEdge)
    .frame(width: ThemeSizes.settingsSidebar, alignment: .leading)
    .frame(maxHeight: .infinity, alignment: .top)
    .background(ThemeWindowColors.sidebar)
    .overlay(alignment: .trailing) {
      Rectangle()
        .fill(ThemeWindowColors.border)
        .frame(width: ThemeSizes.hairline)
    }
  }
}
