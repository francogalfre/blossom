import Bridge
import SwiftUI

struct QuestionsView: View {
  let model: NotchModel
  let request: PendingRequest
  let questions: [AskedQuestion]
  @State private var isRefused = false

  var body: some View {
    let step = model.draft(of: request).step(of: questions)

    VStack(alignment: .leading, spacing: ThemeSpacing.answer) {
      if questions.count > 1 {
        QuestionPositionView(step: step, count: questions.count) {
          _ = model.previousQuestion(of: request)
        }
      }
      answers
        .id(step)
    }
    .onChange(of: step) {
      isRefused = false
      if let question = model.question(of: request, in: questions) {
        SpokenAnnouncement.say(question.text)
      }
    }
  }

  @ViewBuilder private var answers: some View {
    if let question = model.question(of: request, in: questions) {
      VStack(spacing: ThemeSpacing.answer) {
        if !question.options.isEmpty {
          QuestionOptionsView(options: question.options) { option in
            model.choose(option, in: request)
          }
        }
        if let key = question.typingKey {
          TypingRowView(
            placeholder: String(localized: "Type an answer"),
            label: String(localized: "Answer to \(question.text)"),
            key: key,
            isFocused: model.draft(of: request).isTyping,
            isRefused: isRefused,
            accent: model.accent,
            focused: { model.startTyping(in: request) },
            left: { model.stopTyping(in: request) },
            cancelled: { model.stopTyping(in: request) },
            submit: { text in
              isRefused = !model.type(text, in: request)
            }
          )
        }
      }
    }
  }
}
