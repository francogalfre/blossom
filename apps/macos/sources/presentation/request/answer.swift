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
        if option.takesNote {
          Image(systemName: ThemeSymbols.note)
            .font(ThemeTypography.caption)
            .accessibilityHidden(true)
        }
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
    .accessibilityHint(hint)
  }

  private var hint: Text {
    guard option.takesNote else { return AnswerLegend.hint(of: key) }
    return Text("Opens a field to write a note for the agent")
  }

  private var isPrimary: Bool {
    option.kind == .allowOnce && key != nil
  }
}
