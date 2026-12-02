import Bridge
import SwiftUI

struct PeekSessionsView: View {
  let model: NotchModel
  let group: PeekGroup

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      HStack(spacing: ThemeSpacing.rowItem) {
        TileView(tile: group.agent, size: .regular)
          .accessibilityHidden(true)
        Text(verbatim: group.agent.displayName)
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
        Text("\(group.rows.count)")
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.textTertiary)
          .rollingDigits(Double(group.rows.count))
          .accessibilityLabel(Text("\(group.rows.count) sessions"))
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .accessibilityElement(children: .combine)
      .accessibilityAddTraits(.isHeader)
      ForEach(group.rows, id: \.identifier) { row in
        SessionRowView(row: row, accent: model.accent) {
          model.open(row)
        }
        .id(row.identifier)
      }
    }
  }
}
