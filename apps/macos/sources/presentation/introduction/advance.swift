import SwiftUI

struct IntroductionButtonView: View {
  let title: LocalizedStringKey
  let height: CGFloat
  let edge: CGFloat
  let action: (_ isChosenWithVoiceOver: Bool) -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button {
      action(false)
    } label: {
      HStack(spacing: ThemeSpacing.introductionKeycap) {
        Text(title)
          .font(ThemeTypography.button)
          .lineLimit(1)
        KeycapView(key: "↩", isOnPrimary: true)
      }
      .padding(.horizontal, edge)
      .frame(height: height)
      .foregroundStyle(ThemeColors.onPrimary)
      .background(ThemeColors.primaryFill, in: shape)
      .contentShape(shape)
    }
    .buttonStyle(.pressing)
    .keyboardShortcut(.return, modifiers: [])
    .accessibilityAction {
      action(true)
    }
    .fixedSize()
  }
}
