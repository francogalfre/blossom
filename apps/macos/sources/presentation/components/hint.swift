import SwiftUI

struct FooterHintView<Keys: View>: View {
  let hint: LocalizedStringKey?
  @ViewBuilder let keys: Keys

  var body: some View {
    HStack(spacing: ThemeSpacing.keycapMeaning) {
      if let hint {
        Text(hint)
          .lineLimit(1)
      }
      Spacer(minLength: ThemeSpacing.keycapMeaning * 2)
      keys
    }
    .font(ThemeTypography.caption)
    .foregroundStyle(ThemeColors.textTertiary)
    .padding(.top, ThemeSpacing.footerTop)
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .padding(.bottom, ThemeSpacing.footerBottom)
    .overlay(alignment: .top) {
      HairlineView()
    }
  }
}
