import Bridge
import SwiftUI

struct RequestHeaderView: View {
  let request: PendingRequest
  let question: AskedQuestion?

  var body: some View {
    HStack(alignment: question == nil ? .center : .top, spacing: ThemeSpacing.headerItem) {
      TileView(tile: request.agent, size: .header)
        .accessibilityHidden(true)
      if let question {
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          Text(verbatim: caption)
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(ThemeSizes.questionOptionLineLimit)
            .fixedSize(horizontal: false, vertical: true)
          Text(verbatim: question.text)
            .font(ThemeTypography.title)
            .foregroundStyle(ThemeColors.text)
            .fixedSize(horizontal: false, vertical: true)
        }
      } else {
        Text(verbatim: Self.title(of: request))
          .font(ThemeTypography.title)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
      }
      Spacer(minLength: 0)
      ChipView(
        label: "Needs you",
        color: ThemeColors.needsYou,
        border: ThemeColors.needsYouChipBorder
      )
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }

  static func title(of request: PendingRequest) -> String {
    switch request.kind {
    case .permission: String(localized: "\(request.agent.displayName) needs permission")
    case .question: String(localized: "\(request.agent.displayName) asks")
    }
  }

  private var caption: String {
    guard case .question(let questions) = request.kind, questions.count > 1 else {
      return Self.title(of: request)
    }
    return String(localized: "\(request.agent.displayName) asks: \(request.description)")
  }
}
