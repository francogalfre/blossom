import SwiftUI

struct IntroductionLinkView: View {
  let title: LocalizedStringKey
  let action: () -> Void
  @State private var isHovered = false

  var body: some View {
    Button(action: action) {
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
  }
}
