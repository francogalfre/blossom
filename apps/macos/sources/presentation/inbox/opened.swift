import Bridge
import SwiftUI

struct InboxOpenedView: View {
  let model: NotchModel
  let row: InboxRow

  var body: some View {
    switch row.matter {
    case .request(let request, let answersInPlace):
      if answersInPlace {
        answers(of: request)
      } else {
        opening(of: request)
      }
    case .waiting(let reason), .failed(let reason, _):
      if let reason {
        Text(verbatim: reason)
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(ThemeSizes.inboxReasonLineLimit)
          .fixedSize(horizontal: false, vertical: true)
      }
    case .done:
      EmptyView()
    }
  }

  @ViewBuilder private func answers(of request: PendingRequest) -> some View {
    switch request.kind {
    case .permission(_, let options, let content):
      shown(Self.text(of: request, content: content))
      HStack(spacing: ThemeSpacing.answer) {
        ForEach(options.indices, id: \.self) { index in
          let option = options[index]
          InboxChoiceButton(
            name: option.name,
            key: option.key,
            isPrimary: option.kind == .allowOnce && option.key != nil
          ) {
            model.answerInPlace(request, with: option.identifier)
          }
        }
      }
    case .question(let questions):
      if let question = questions.first {
        Text(verbatim: question.text)
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.text)
          .fixedSize(horizontal: false, vertical: true)
        HStack(spacing: ThemeSpacing.answer) {
          ForEach(question.options.indices, id: \.self) { index in
            let option = question.options[index]
            InboxChoiceButton(name: option.name, key: option.key, isPrimary: false) {
              model.answerInPlace(request, choosing: option)
            }
          }
        }
      }
    }
  }

  private func opening(of request: PendingRequest) -> some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
      Text(verbatim: request.description)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .lineLimit(ThemeSizes.inboxReasonLineLimit)
      HStack(spacing: ThemeSpacing.keycapMeaning) {
        KeycapView(key: "↩", isOnPrimary: false)
        Text("open to answer")
      }
      .font(ThemeTypography.caption)
      .foregroundStyle(ThemeColors.textTertiary)
    }
  }

  private func shown(_ text: String) -> some View {
    Text(verbatim: text)
      .font(ThemeTypography.code)
      .foregroundStyle(ThemeColors.text)
      .fixedSize(horizontal: false, vertical: true)
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.vertical, ThemeSpacing.inboxTextVertical)
      .padding(.horizontal, ThemeSpacing.inboxTextHorizontal)
      .background(
        ThemeColors.raised,
        in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
      )
  }

  private static func text(of request: PendingRequest, content: RequestContent?) -> String {
    guard case .command(let text, _)? = content else { return request.description }
    return text
  }
}
