import SwiftUI

struct SettingsSidebarView: View {
  let model: SettingsModel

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
        item("General", symbol: ThemeSymbols.general, opening: .general)
        item(
          "Agents",
          symbol: ThemeSymbols.agents,
          detail: String(model.adapters.count),
          opening: .agents
        )
        item(
          "Plugins",
          symbol: ThemeSymbols.plugins,
          detail: String(model.plugins.count),
          opening: .plugins
        )
        item("Shortcuts", symbol: ThemeSymbols.shortcuts, opening: .shortcuts)
      }

      Spacer(minLength: 0)

      if model.hasUnsavedConfiguration {
        UnsavedNoticeView()
      }

      item("About", symbol: ThemeSymbols.about, detail: model.version, opening: .about)
    }
    .padding(.top, ThemeSpacing.sidebarTop)
    .padding(.horizontal, ThemeSpacing.sidebarEdge)
    .padding(.bottom, ThemeSpacing.sidebarEdge)
    .frame(width: ThemeSizes.settingsSidebar, alignment: .leading)
    .frame(maxHeight: .infinity, alignment: .top)
    .background(ThemeWindowColors.sidebar)
    .overlay(alignment: .trailing) {
      Rectangle()
        .fill(ThemeWindowColors.border)
        .frame(width: ThemeSizes.hairline)
    }
  }

  private func item(
    _ title: LocalizedStringKey,
    symbol: String,
    detail: String? = nil,
    opening section: SettingsSection
  ) -> some View {
    SidebarItemView(
      title: title,
      symbol: symbol,
      detail: detail,
      isSelected: model.section == section
    ) {
      model.section = section
    }
  }
}
