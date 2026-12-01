import SwiftUI

struct SidebarItemView: View {
  let title: LocalizedStringKey
  let symbol: String
  let detail: String?
  let isSelected: Bool
  let select: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: select) {
      HStack(spacing: ThemeSpacing.sidebarItemContent) {
        Image(systemName: symbol)
          .resizable()
          .scaledToFit()
          .frame(width: ThemeSizes.sidebarIcon, height: ThemeSizes.sidebarIcon)
          .accessibilityHidden(true)
        Text(title)
          .font(isSelected ? ThemeTypography.bodySelected : ThemeTypography.body)
          .lineLimit(1)
        Spacer(minLength: 0)
        if let detail {
          Text(verbatim: detail)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        }
      }
      .foregroundStyle(ThemeWindowColors.text)
      .padding(.horizontal, ThemeSpacing.sidebarItemEdge)
      .frame(height: ThemeSizes.sidebarItem)
      .background {
        if isSelected {
          shape.fill(ThemeWindowColors.selectedItem)
        }
      }
      .contentShape(shape)
      .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .accessibilityAddTraits(isSelected ? .isSelected : [])
  }
}
