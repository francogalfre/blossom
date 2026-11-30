import SwiftUI

struct RequestFooterView: View {
  let putOff: () -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.keycapMeaning) {
      Text("Keys answer only after you hover or click")
        .lineLimit(1)
      Spacer(minLength: 0)
      Button(action: putOff) {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          KeycapView(key: "esc", isOnPrimary: false)
          Text("later")
        }
        .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
      .keyboardShortcut(.cancelAction)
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
