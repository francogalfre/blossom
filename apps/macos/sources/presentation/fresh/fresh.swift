import Bridge
import SwiftUI

struct NewSessionPanelView: View {
  let model: NotchModel
  let form: ShownNewSession
  @State private var refusal: String?

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        prompt
        NewSessionStartersView(model: model, agents: form.agents)
        NewSessionPlacesView(model: model, form: form)
        NewSessionWorktreeView(model: model, form: form)
        NewSessionApprovalsView(model: model, approval: form.approval)
        VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
          if let sentence {
            Text(verbatim: sentence)
              .foregroundStyle(ThemeColors.text)
          }
          Text(
            form.isMakingAWorktree
              ? "Making the worktree…"
              : form.isStarting
                ? "Starting…" : "Runs in the background. Its requests come to the notch."
          )
          .foregroundStyle(ThemeColors.textSecondary)
        }
        .font(ThemeTypography.caption)
        .fixedSize(horizontal: false, vertical: true)
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      FooterHintView(hint: nil) {
        Button {
          start()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "⌘↩", isOnPrimary: false)
            Text("start")
          }
          .contentShape(Rectangle())
        }
        Button {
          model.stepBack()
        } label: {
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            KeycapView(key: "esc", isOnPrimary: false)
            Text("close")
          }
          .contentShape(Rectangle())
        }
      }
      .buttonStyle(.plain)
    }
    .onChange(of: form.refusal) {
      refusal = nil
    }
    .onChange(of: form.worktreeFailure) {
      refusal = nil
    }
  }

  private var prompt: some View {
    let label = String(localized: "What should it do")
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.field, style: .continuous)

    return VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      Text(verbatim: label)
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      LinesFieldView(
        text: model.newSessionDraft,
        label: label,
        change: { text in
          model.typeNewSession(text)
          refusal = nil
        },
        pressReturn: nil,
        pressCommandReturn: { start() },
        pressCommandPeriod: nil,
        pressEscape: { model.stepBack() }
      )
      .frame(height: ThemeSizes.replyField)
      .background(ThemeColors.raised, in: shape)
      .overlay(
        shape.strokeBorder(ThemeAccents.color(of: model.accent), lineWidth: ThemeSizes.fieldBorder)
      )
    }
  }

  private var sentence: String? {
    if let refusal {
      return refusal
    }
    if let failure = form.worktreeFailure {
      return GitSentences.sentence(of: failure)
    }
    let agent = form.agents.first(where: \.isChosen) ?? form.agents.first
    return form.refusal.map {
      NewSessionOutcome.sentence(of: $0, agent: agent?.tile.displayName ?? "")
    }
  }

  private func start() {
    let outcome = model.startNewSession()
    if outcome != .paused {
      refusal = outcome.sentence
    }
  }
}
