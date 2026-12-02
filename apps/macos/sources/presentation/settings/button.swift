import SwiftUI

struct WindowButtonView: View {
  let title: LocalizedStringKey
  let isPrimary: Bool
  var symbol: String?
  let action: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: action) {
      HStack(spacing: ThemeSpacing.addSymbol) {
        if let symbol {
          Image(systemName: symbol)
            .font(ThemeTypography.addSymbol)
            .accessibilityHidden(true)
        }
        Text(title)
          .font(ThemeTypography.button)
      }
      .foregroundStyle(
        isPrimary
          ? AnyShapeStyle(ThemeWindowColors.onPrimary) : AnyShapeStyle(ThemeWindowColors.text)
      )
      .lineLimit(1)
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(height: ThemeSizes.control)
      .background(
        isPrimary
          ? AnyShapeStyle(ThemeWindowColors.primaryFill)
          : AnyShapeStyle(ThemeWindowColors.controlFill),
        in: shape
      )
      .overlay {
        if !isPrimary {
          shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        }
      }
      .contentShape(shape)
      .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.pressing)
    .focusEffectDisabled()
    .fixedSize()
  }
}
