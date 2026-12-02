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
      isFocused: model.draft(of: request).isTyping,
      isRefused: isRefused,
      accent: model.accent,
      focused: { model.startTyping(in: request) },
      left: { model.stopTyping(in: request) },
      cancelled: { model.closeNote(of: request) },
      submit: { note in
        isRefused = !model.resolve(request, withNote: note)
      }
    )
  }
}
