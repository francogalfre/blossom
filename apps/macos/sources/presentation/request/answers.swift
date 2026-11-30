import Bridge
import SwiftUI

struct RequestAnswersView: View {
  let options: [PermissionOption]
  let answer: (PermissionOption) -> Void

  var body: some View {
    RequestAnswersLayout {
      ForEach(options.indices, id: \.self) { index in
        let option = options[index]
        RequestAnswerButton(
          option: option,
          hasKey: options.firstIndex { $0.kind == option.kind } == index
        ) {
          answer(option)
        }
      }
    }
  }
}
