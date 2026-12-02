import Bridge
import SwiftUI

struct IntroductionView: View {
  let model: NotchModel
  let introduction: Introduction

  var body: some View {
    VStack(alignment: .leading, spacing: 0) {
      switch introduction.step {
      case .welcome:
        IntroductionGreetingView(accent: model.accent) { isChosenWithVoiceOver in
          model.continueIntroduction(isChosenWithVoiceOver: isChosenWithVoiceOver)
        }
      case .agents:
        IntroductionRosterView(
          agents: introduction.agents,
          accent: model.accent,
          mark: { agent, isMarked, isChosenWithVoiceOver in
            model.mark(agent, isMarked: isMarked, isChosenWithVoiceOver: isChosenWithVoiceOver)
          },
          bringOwnAgent: {
            model.bringOwnAgent()
          },
          proceed: { isChosenWithVoiceOver in
            model.continueIntroduction(isChosenWithVoiceOver: isChosenWithVoiceOver)
          }
        )
      case .keyboard:
        IntroductionKeyboardView(
          shortcut: introduction.shortcut,
          accent: model.accent,
          useAnotherShortcut: {
            model.useAnotherShortcut()
          },
          skip: { isChosenWithVoiceOver in
            model.continueIntroduction(isChosenWithVoiceOver: isChosenWithVoiceOver)
          }
        )
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .accessibilityAction(.escape) {
      model.closeIntroduction()
    }
    .onAppear {
      SpokenAnnouncement.post(Self.caption(of: introduction), Self.heading(of: introduction))
    }
  }

  static func caption(of introduction: Introduction) -> String {
    let name =
      switch introduction.step {
      case .welcome: String(localized: "Welcome")
      case .agents: String(localized: "Agents")
      case .keyboard: String(localized: "Keyboard")
      }
    return String(
      localized: "\(name) · \(Int(introduction.position)) of \(Int(introduction.count))")
  }

  static func heading(of introduction: Introduction) -> String {
    switch introduction.step {
    case .welcome: String(localized: "Blossom lives up here")
    case .agents: String(localized: "Choose the agents Blossom connects")
    case .keyboard:
      String(localized: "Press \(introduction.shortcut.spokenKeys)")
    }
  }
}
