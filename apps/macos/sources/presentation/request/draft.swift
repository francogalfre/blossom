import Bridge
import Foundation

struct AnswerDraft {
  let requestIdentifier: String
  var answers: [QuestionAnswer] = []
  var notedOptionIdentifier: String?
  var isTyping = false
  var typedText = ""
  var changedAt = -TimeInterval.infinity

  func step(of questions: [AskedQuestion]) -> Int {
    min(answers.count, max(questions.count - 1, 0))
  }

  func hasPaused(at instant: TimeInterval) -> Bool {
    instant - changedAt >= ThemeMotion.requestAnswerPause
  }
}
