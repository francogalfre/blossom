import Bridge
import SwiftUI

struct PluginButtonView: View {
  static let fill = ThemeColors.raised

  let button: PluginButton
  let accent: Accent?
  let press: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: press) {
      Text(verbatim: button.label)
        .font(ThemeTypography.button)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(1)
        .padding(.horizontal, ThemeSpacing.controlEdge)
        .frame(height: ThemeSizes.control)
        .background(Self.fill, in: shape)
        .overlay {
          if let accent {
            shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing)
          } else {
            shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline)
          }
        }
        .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .accessibilityAddTraits(accent == nil ? [] : .isSelected)
  }
}
