import SwiftUI

struct IntroductionLinkView: View {
  let title: LocalizedStringKey
  let action: (_ isChosenWithVoiceOver: Bool) -> Void
  @State private var isHovered = false

  var body: some View {
    Button {
      action(false)
    } label: {
      Text(title)
        .font(ThemeTypography.caption)
        .foregroundStyle(isHovered ? ThemeColors.text : ThemeColors.textSecondary)
        .underline()
        .lineLimit(1)
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .fixedSize()
    .onHover { isHovered = $0 }
    .accessibilityAction {
      action(true)
    }
  }
}
