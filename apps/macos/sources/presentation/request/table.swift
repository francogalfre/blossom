import Bridge
import SwiftUI

struct PlanTableView: View {
  let rows: [[[PlanSpan]]]

  var body: some View {
    Grid(alignment: .leading, horizontalSpacing: ThemeSpacing.tableCell, verticalSpacing: 0) {
      ForEach(rows.indices, id: \.self) { row in
        if row > 0 {
          HairlineView()
            .gridCellUnsizedAxes(.horizontal)
        }
        GridRow {
          ForEach(rows[row].indices, id: \.self) { cell in
            Text(
              PlanText.attributed(
                rows[row][cell],
                font: row == 0 ? ThemeTypography.planStrong : ThemeTypography.body,
                isHeading: row == 0
              )
            )
            .foregroundStyle(ThemeColors.text)
            .fixedSize(horizontal: false, vertical: true)
            .padding(.vertical, ThemeSpacing.changedLine)
          }
        }
      }
    }
  }
}
