import Bridge
import SwiftUI

struct RequestAnswersView: View {
  let options: [PermissionOption]
  let answer: (PermissionOption) -> Void

  var body: some View {
    RequestAnswersLayout(arrangements: arrangements) {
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

  var arrangements: [[[Int]]] {
    let oneRow = [Array(options.indices)]
    let rowsByAnswer = [true, false]
      .map { isAllowing in
        options.indices.filter { allows(options[$0].kind) == isAllowing }
      }
      .filter { !$0.isEmpty }
    guard rowsByAnswer.count > 1 else { return [oneRow] }
    guard options.count <= ThemeSizes.requestAnswerRowLimit else { return [rowsByAnswer] }
    return [oneRow, rowsByAnswer]
  }

  private func allows(_ kind: PermissionOptionKind) -> Bool {
    switch kind {
    case .allowOnce, .allowAlways: true
    case .rejectOnce, .rejectAlways: false
    }
  }
}
