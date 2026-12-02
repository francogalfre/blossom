import SwiftUI

struct AdapterInset: ViewModifier {
  func body(content: Content) -> some View {
    content
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .padding(.vertical, ThemeSpacing.stoppedVertical)
      .background(
        ThemeWindowColors.controlFill,
        in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
      )
      .padding(.leading, ThemeSizes.settingsTile + ThemeSpacing.adapterRowItem)
      .padding(.horizontal, ThemeSpacing.rowEdge)
      .padding(.bottom, ThemeSpacing.rowEdge)
  }
}
