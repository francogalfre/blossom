import Bridge
import SwiftUI

struct IntroductionView: View {
  let model: NotchModel
  let introduction: Introduction

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        switch introduction.step {
        case .welcome:
          IntroductionGreetingView(accent: model.accent)
        case .agents:
          IntroductionRosterView(adapters: introduction.adapters) {
            model.openSettings()
          }
        case .login:
          IntroductionOfferView(opensAtLogin: introduction.opensAtLogin) {
            model.openAtLogin(!introduction.opensAtLogin)
          }
        }
        advance
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      FooterHintView(hint: "Keys work only after you hover or click") {
        Button {
          model.closeIntroduction()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "esc", isOnPrimary: false)
            Text("close")
          }
          .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .keyboardShortcut(.cancelAction)
      }
    }
    .onAppear {
      SpokenAnnouncement.post(Self.caption(of: introduction), Self.heading(of: introduction.step))
    }
  }

  static func heading(of step: IntroductionStep) -> String {
    switch step {
    case .welcome: String(localized: "Blossom lives up here")
    case .agents: String(localized: "Your agents")
    case .login: String(localized: "Open Blossom at login?")
    }
  }

  static func caption(of introduction: Introduction) -> String {
    String(localized: "Step \(Int(introduction.position)) of \(Int(introduction.count))")
  }

  private var advance: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    return Button {
      model.continueIntroduction()
    } label: {
      HStack(spacing: ThemeSpacing.controlItem) {
        Text(advanceTitle)
          .font(ThemeTypography.button)
          .lineLimit(1)
        KeycapView(key: "↩", isOnPrimary: true)
      }
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(maxWidth: .infinity)
      .frame(height: ThemeSizes.requestControl)
      .foregroundStyle(ThemeColors.onPrimary)
      .background(ThemeColors.primaryFill, in: shape)
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .keyboardShortcut(.return, modifiers: [])
  }

  private var advanceTitle: LocalizedStringKey {
    switch introduction.step {
    case .welcome: "Find my agents"
    case .agents: "Continue"
    case .login: "Done"
    }
  }
}
