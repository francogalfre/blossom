import Bridge
import SwiftUI

struct QuestionOptionsView: View {
  let options: [QuestionOption]
  let answer: (QuestionOption) -> Void

  var body: some View {
    VStack(spacing: ThemeSpacing.answer) {
      ForEach(options.indices, id: \.self) { index in
        QuestionOptionButton(option: options[index], position: index + 1) {
          answer(options[index])
        }
      }
    }
  }
}
