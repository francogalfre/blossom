import Bridge
import SwiftUI

enum AnswerLegend {
  static func label(of key: AnswerKey) -> LocalizedStringKey {
    LocalizedStringKey(text(of: key))
  }

  static func text(of key: AnswerKey) -> String {
    (key.holdsShift ? "⇧" : "") + key.character.uppercased()
  }

  static func hint(of key: AnswerKey?) -> Text {
    guard let key else { return Text(verbatim: "") }
    return Text("Answers to \(text(of: key))")
  }
}
