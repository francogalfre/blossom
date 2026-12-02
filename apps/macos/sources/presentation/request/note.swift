import Bridge
import SwiftUI

struct RequestNoteView: View {
  let model: NotchModel
  let request: PendingRequest
  let option: PermissionOption
  @State private var isRefused = false

  var body: some View {
    TypingRowView(
      placeholder: String(localized: "Tell the agent what to change"),
      label: String(localized: "Note sent with \(option.name)"),
      key: nil,
      isTyping: true,
      isRefused: isRefused,
      accent: model.accent,
      start: {},
      change: { model.type($0, in: request) },
      submit: { isRefused = !model.resolveWithNote(request) },
      leave: { model.leaveTyping(in: request) }
    )
  }
}
