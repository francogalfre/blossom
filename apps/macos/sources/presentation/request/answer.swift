import Bridge
import SwiftUI

struct RequestAnswerButton: View {
  let option: PermissionOption
  let key: AnswerKey?
  let canBeClicked: Bool
  let answer: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: answer) {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(verbatim: option.name)
          .font(ThemeTypography.button)
          .lineLimit(1)
        if let key {
          KeycapView(key: AnswerLegend.label(of: key), isOnPrimary: isPrimary)
        }
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(maxWidth: .infinity)
      .frame(height: ThemeSizes.requestControl)
      .foregroundStyle(isPrimary ? ThemeColors.onPrimary : ThemeColors.text)
      .background(isPrimary ? ThemeColors.primaryFill : ThemeColors.raised, in: shape)
      .overlay(
        shape.strokeBorder(
          isPrimary ? AnyShapeStyle(ThemeColors.primaryFill) : AnyShapeStyle(ThemeColors.hairline),
          lineWidth: ThemeSizes.hairline
        )
      )
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .disabled(!canBeClicked)
    .opacity(canBeClicked ? ThemeOpacity.shown : ThemeOpacity.disabled)
    .accessibilityHint(AnswerLegend.hint(of: key))
  }

  private var isPrimary: Bool {
    option.kind == .allowOnce && key != nil
  }
}
