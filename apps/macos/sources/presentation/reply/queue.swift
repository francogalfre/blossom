import SwiftUI

struct ReplyQueueView: View {
  let queued: [String]
  let unqueue: (String) -> Void

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.replyBlock) {
      Text("Sent when it stops · \(queued.count)")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
      StepsView(count: queued.count, currentIndex: nil, limit: ThemeSizes.replyQueueLimit) {
        index in
        row(queued[index])
          .padding(.bottom, index < queued.count - 1 ? ThemeSpacing.replyBlock : 0)
      }
    }
  }

  private func row(_ prompt: String) -> some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      Text(verbatim: prompt)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.text)
        .lineLimit(ThemeSizes.questionOptionLineLimit)
        .frame(maxWidth: .infinity, alignment: .leading)
      Button {
        unqueue(prompt)
      } label: {
        Image(systemName: ThemeSymbols.unqueue)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .frame(width: ThemeSizes.control, height: ThemeSizes.control)
          .contentShape(Rectangle())
      }
      .buttonStyle(.pressing)
      .help(Text("Remove from the queue"))
      .accessibilityLabel(Text("Remove from the queue"))
    }
    .padding(.vertical, ThemeSpacing.queuedVertical)
    .padding(.leading, ThemeSpacing.queuedLeading)
    .padding(.trailing, ThemeSpacing.queuedTrailing)
    .background(
      ThemeColors.raised,
      in: RoundedRectangle(cornerRadius: ThemeRadii.field, style: .continuous)
    )
  }
}
