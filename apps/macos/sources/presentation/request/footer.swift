import SwiftUI

struct RequestFooterView: View {
  let putOff: () -> Void

  var body: some View {
    FooterHintView(hint: "Keys answer only after you hover or click") {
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
  }
}
