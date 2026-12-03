import SwiftUI

struct RequestFooterView: View {
  let scrolls: Bool
  let goesBack: Bool
  let escape: () -> Void

  var body: some View {
    FooterHintView(hint: "Keys answer only after you hover or click") {
      if scrolls {
        KeycapView(key: "↑↓", isOnPrimary: false)
        Text("scroll")
      }
      Button(action: escape) {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          KeycapView(key: "esc", isOnPrimary: false)
          Text(goesBack ? "back" : "later")
        }
        .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
    }
  }
}
