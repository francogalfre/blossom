import SwiftUI

struct ReplyHintsView: View {
  let isWorking: Bool
  let canInterrupt: Bool
  let canReply: Bool
  let submit: () -> Void
  let back: () -> Void

  var body: some View {
    FooterHintView(hint: nil) {
      if canReply {
        Button(action: submit) {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "↩", isOnPrimary: false)
            Text(isWorking ? "queue" : "send")
          }
          .contentShape(Rectangle())
        }
        if isWorking {
          if canInterrupt {
            KeycapView(key: "⌘↩", isOnPrimary: false)
            Text("interrupt")
            KeycapView(key: "⌘.", isOnPrimary: false)
            Text("stop")
          }
        } else {
          KeycapView(key: "⇧↩", isOnPrimary: false)
          Text("line")
        }
      }
      Button(action: back) {
        HStack(spacing: ThemeSpacing.keycapMeaning) {
          KeycapView(key: "esc", isOnPrimary: false)
          Text("back")
        }
        .contentShape(Rectangle())
      }
    }
    .buttonStyle(.plain)
  }
}
