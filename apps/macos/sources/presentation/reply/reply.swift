import Bridge
import SwiftUI

struct ReplyPanelView: View {
  let model: NotchModel
  let reply: ShownReply
  @State private var draft = ""
  @State private var draftVersion = 0
  @State private var refusal: String?

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: ThemeSpacing.panelBlock) {
        ReplyHeadlineView(reply: reply)
        if !reply.isWorking, let changes = reply.detail.changes {
          ReplyChangesView(
            changes: changes,
            canJump: reply.detail.canJumpToTerminal,
            jump: { model.jumpToTerminal(from: reply) }
          )
        }
        if reply.isWorking, !reply.detail.steps.isEmpty {
          steps
        }
        if reply.isWorking, !reply.queued.isEmpty {
          ReplyQueueView(queued: reply.queued) { prompt in
            model.unqueue(prompt, in: reply)
          }
        }
        if reply.canReply {
          writing
        }
        if let sentence {
          Text(verbatim: sentence)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.top, ThemeSpacing.panelTop)
      .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
      ReplyHintsView(
        isWorking: reply.isWorking,
        canInterrupt: reply.canInterrupt,
        canReply: reply.canReply,
        submit: { submit() },
        back: { model.stepBack() }
      )
    }
    .onChange(of: reply.failedPrompt) { _, failedPrompt in
      if let failedPrompt, draft.isEmpty {
        replace(with: failedPrompt)
      }
    }
    .task(id: model.isStopAsked(in: reply)) {
      guard model.isStopAsked(in: reply) else { return }
      try? await Task.sleep(for: .seconds(ThemeMotion.stopConfirmation))
      guard !Task.isCancelled else { return }
      model.forgetStop()
    }
  }

  private var writing: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      ReplyComposerView(
        reply: reply,
        accent: model.accent,
        text: draft,
        version: draftVersion,
        change: { text in
          draft = text
          refusal = nil
        },
        submit: { submit() },
        interrupt: { interrupt() },
        stop: { model.stop(reply) },
        close: { model.stepBack() }
      )
      if reply.isWorking {
        ReplySteeringView(
          canInterrupt: reply.canInterrupt,
          isStopAsked: model.isStopAsked(in: reply),
          stop: { model.stop(reply) },
          interrupt: { interrupt() },
          queue: { submit() }
        )
      } else {
        ReplySuggestionsView { suggestion in
          replace(with: draft.isEmpty ? suggestion : draft + "\n" + suggestion)
          refusal = nil
        }
        Text("Continues this session in the background. Its requests come here.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
  }

  private var steps: some View {
    let steps = reply.detail.steps

    return StepsView(
      count: steps.count,
      currentIndex: steps.firstIndex { $0.status == .working },
      limit: ThemeSizes.replyStepsLimit
    ) { index in
      StepRowView(step: steps[index], isCounting: true)
    }
  }

  private var sentence: String? {
    if let refusal {
      return refusal
    }
    return reply.failure.map {
      ReplyRefusals.sentence(of: $0, agent: reply.detail.agent.displayName)
    }
  }

  private func submit() {
    follow(model.submit(draft, to: reply))
  }

  private func interrupt() {
    follow(model.interrupt(with: draft, in: reply))
  }

  private func replace(with text: String) {
    draft = text
    draftVersion += 1
  }

  private func follow(_ outcome: ReplyOutcome) {
    if outcome == .sent {
      replace(with: "")
      model.forgetStop()
    }
    if outcome != .paused {
      refusal = ReplyRefusals.sentence(of: outcome)
    }
  }
}
