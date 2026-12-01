import Bridge
import SwiftUI

struct RequestAnswersView: View {
  let options: [PermissionOption]
  let hasBeenRead: Bool
  let answer: (PermissionOption) -> Void
  @Environment(\.accessibilityVoiceOverEnabled) private var isVoiceOverOn

  var body: some View {
    RequestAnswersLayout(arrangements: arrangements) {
      ForEach(options.indices, id: \.self) { index in
        let option = options[index]
        RequestAnswerButton(
          option: option,
          key: key(at: index),
          canBeClicked: canBeClicked(at: index)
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
        options.indices.filter { options[$0].isApproval == isAllowing }
      }
      .filter { !$0.isEmpty }
    guard rowsByAnswer.count > 1 else { return [oneRow] }
    guard options.count <= ThemeSizes.requestAnswerRowLimit else { return [rowsByAnswer] }
    return [oneRow, rowsByAnswer]
  }

  func key(at index: Int) -> AnswerKey? {
    canBeAnsweredWithoutReading(options[index]) ? options[index].key : nil
  }

  func canBeClicked(at index: Int) -> Bool {
    canBeAnsweredWithoutReading(options[index]) || (isVoiceOverOn && options[index].canBeChosen)
  }

  private func canBeAnsweredWithoutReading(_ option: PermissionOption) -> Bool {
    option.canBeChosen && (!option.isApproval || hasBeenRead)
  }
}
