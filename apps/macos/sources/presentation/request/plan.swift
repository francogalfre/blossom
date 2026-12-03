import Bridge
import SwiftUI

struct RequestPlanView: View {
  let blocks: [PlanBlock]
  let scrollsWithKeys: Bool

  var body: some View {
    ContentScrollView(
      rowCount: blocks.count,
      label: String(localized: "The plan"),
      scrollsWithKeys: scrollsWithKeys
    ) { index in
      PlanBlockView(block: blocks[index])
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
        .padding(.vertical, ThemeSpacing.changedLine)
        .padding(.top, index > 0 && Self.opensASection(blocks[index]) ? ThemeSpacing.planBlock : 0)
    }
  }

  private static func opensASection(_ block: PlanBlock) -> Bool {
    switch block.kind {
    case .heading, .paragraph, .code, .table: true
    case .item, .rule: false
    }
  }
}
