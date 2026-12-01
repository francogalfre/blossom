import SwiftUI

struct WindowButtonView: View {
  let title: LocalizedStringKey
  let isPrimary: Bool
  let action: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: action) {
      Text(title)
        .font(ThemeTypography.button)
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
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .fixedSize()
  }
}
