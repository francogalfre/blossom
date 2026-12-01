import SwiftUI

struct SidebarItemView: View {
  let title: LocalizedStringKey
  let symbol: String

  var body: some View {
    HStack(spacing: ThemeSpacing.sidebarItemContent) {
      Image(systemName: symbol)
        .resizable()
        .scaledToFit()
        .frame(width: ThemeSizes.sidebarIcon, height: ThemeSizes.sidebarIcon)
        .accessibilityHidden(true)
      Text(title)
        .font(ThemeTypography.bodySelected)
        .lineLimit(1)
    }
    .foregroundStyle(ThemeWindowColors.text)
    .padding(.horizontal, ThemeSpacing.sidebarItemEdge)
    .frame(maxWidth: .infinity, alignment: .leading)
    .frame(height: ThemeSizes.sidebarItem)
    .background(
      ThemeWindowColors.selectedItem,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isSelected)
  }
}
