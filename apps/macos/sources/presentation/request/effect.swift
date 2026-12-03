import Bridge
import SwiftUI

struct RequestContentView: View {
  let content: RequestContent
  let scrollsWithKeys: Bool

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
      switch content {
      case .changes(let changes, _):
        RequestChangesView(changes: changes, scrollsWithKeys: scrollsWithKeys)
      case .command(let text, _):
        RequestCommandView(text: text, scrollsWithKeys: scrollsWithKeys)
      case .plan(let blocks, _):
        RequestPlanView(blocks: blocks, scrollsWithKeys: scrollsWithKeys)
      }
      if Self.isCut(content) {
        Text("Cut: the rest is in the terminal")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    }
  }

  static func isCut(_ content: RequestContent) -> Bool {
    switch content {
    case .changes(_, let isCut), .command(_, let isCut), .plan(_, let isCut): isCut
    }
  }
}
