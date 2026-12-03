import Bridge
import SwiftUI

struct ReplyComposerView: View {
  let reply: ShownReply
  let accent: Accent
  let text: String
  let version: Int
  let change: (String) -> Void
  let submit: () -> Void
  let interrupt: () -> Void
  let stop: () -> Void
  let close: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.field, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      Text(verbatim: label)
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      LinesFieldView(
        text: text,
        version: version,
        label: label,
        change: change,
        pressReturn: submit,
        pressCommandReturn: interrupt,
        pressCommandPeriod: stop,
        pressEscape: close
      )
      .overlay(alignment: .topLeading) {
        if text.isEmpty {
          Text(verbatim: placeholder)
            .font(ThemeTypography.body)
            .foregroundStyle(ThemeColors.textTertiary)
            .padding(.horizontal, ThemeSpacing.fieldTextEdge)
            .padding(.vertical, ThemeSpacing.fieldInset.height)
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
      }
      .frame(height: reply.isWorking ? ThemeSizes.steerField : ThemeSizes.replyField)
      .background(ThemeColors.raised, in: shape)
      .overlay(
        shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.fieldBorder)
      )
    }
  }

  private var label: String {
    let agent = reply.detail.agent.displayName
    return reply.isWorking
      ? String(localized: "Say something to \(agent)") : String(localized: "Reply to \(agent)")
  }

  private var placeholder: String {
    reply.isWorking
      ? String(localized: "Queue the next instruction, or interrupt with it")
      : String(localized: "What should it do next?")
  }
}
