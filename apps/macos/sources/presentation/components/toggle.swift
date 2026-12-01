import SwiftUI

struct ToggleButtonView: View {
  let title: LocalizedStringKey
  let label: LocalizedStringKey
  @Binding var isOn: Bool

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button {
      isOn.toggle()
    } label: {
      Text(title)
        .font(ThemeTypography.button)
        .foregroundStyle(ThemeWindowColors.text)
        .lineLimit(1)
        .padding(.horizontal, ThemeSpacing.controlEdge)
        .frame(height: ThemeSizes.control)
        .background(ThemeWindowColors.controlFill, in: shape)
        .overlay {
          if isOn {
            shape.strokeBorder(.tint, lineWidth: ThemeSizes.pressedToggleBorder)
          } else {
            shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
          }
        }
        .contentShape(shape)
        .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .accessibilityRepresentation {
      Toggle(label, isOn: $isOn)
        .toggleStyle(.button)
    }
  }
}
