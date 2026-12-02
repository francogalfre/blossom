import SwiftUI

struct IntroductionButtonView: View {
  let title: LocalizedStringKey
  let height: CGFloat
  let edge: CGFloat
  let action: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: action) {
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
    .buttonStyle(.plain)
    .keyboardShortcut(.return, modifiers: [])
    .fixedSize()
  }
}
