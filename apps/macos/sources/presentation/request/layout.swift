import SwiftUI

struct RequestAnswersLayout: Layout {
  let arrangements: [[[Int]]]

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let ideals = subviews.map { $0.sizeThatFits(.unspecified) }
    let idealWidths = ideals.map(\.width)
    let rows = rows(fitting: proposal.width, idealWidths: idealWidths)
    let rowHeight = ideals.map(\.height).max() ?? 0
    return CGSize(
      width: proposal.width ?? rows.map { width(of: $0, idealWidths: idealWidths) }.max() ?? 0,
      height: rowHeight * CGFloat(rows.count) + spacing(between: rows.count)
    )
  }

  func placeSubviews(
    in bounds: CGRect,
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout ()
  ) {
    let idealWidths = subviews.map { $0.sizeThatFits(.unspecified).width }
    let rows = rows(fitting: bounds.width, idealWidths: idealWidths)
    let rowHeight = (bounds.height - spacing(between: rows.count)) / CGFloat(max(rows.count, 1))
    var top = bounds.minY
    for row in rows {
      let widths = widths(
        of: row.map { idealWidths[$0] },
        filling: bounds.width - spacing(between: row.count)
      )
      var leading = bounds.minX
      for (index, width) in zip(row, widths) {
        subviews[index].place(
          at: CGPoint(x: leading, y: top),
          proposal: ProposedViewSize(width: width, height: rowHeight)
        )
        leading += width + ThemeSpacing.answer
      }
      top += rowHeight + ThemeSpacing.answer
    }
  }

  func rows(fitting available: CGFloat?, idealWidths: [CGFloat]) -> [[Int]] {
    let fitting = arrangements.first { rows in
      rows.allSatisfy { width(of: $0, idealWidths: idealWidths) <= available ?? .infinity }
    }
    return fitting ?? arrangements.last ?? []
  }

  private func width(of row: [Int], idealWidths: [CGFloat]) -> CGFloat {
    row.map { idealWidths[$0] }.reduce(spacing(between: row.count), +)
  }

  private func spacing(between count: Int) -> CGFloat {
    ThemeSpacing.answer * CGFloat(max(count - 1, 0))
  }

  private func widths(of ideals: [CGFloat], filling available: CGFloat) -> [CGFloat] {
    let hasRoomToSpare = ideals.reduce(0, +) < available
    var level = available / CGFloat(ideals.count)
    var settledCount = 0
    while true {
      let settled = ideals.filter { hasRoomToSpare ? $0 > level : $0 < level }
      if settled.count == settledCount || settled.count == ideals.count {
        return ideals.map { hasRoomToSpare ? max($0, level) : min($0, level) }
      }
      settledCount = settled.count
      level = (available - settled.reduce(0, +)) / CGFloat(ideals.count - settled.count)
    }
  }
}
