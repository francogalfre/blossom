import SwiftUI

struct RequestAnswersLayout: Layout {
  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let ideals = subviews.map { $0.sizeThatFits(.unspecified) }
    let idealWidth = ideals.map(\.width).reduce(spacing(between: subviews), +)
    return CGSize(
      width: proposal.width ?? idealWidth,
      height: ideals.map(\.height).max() ?? 0
    )
  }

  func placeSubviews(
    in bounds: CGRect,
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout ()
  ) {
    let ideals = subviews.map { $0.sizeThatFits(.unspecified).width }
    let widths = widths(of: ideals, filling: bounds.width - spacing(between: subviews))
    var leading = bounds.minX
    for (subview, width) in zip(subviews, widths) {
      subview.place(
        at: CGPoint(x: leading, y: bounds.minY),
        proposal: ProposedViewSize(width: width, height: bounds.height)
      )
      leading += width + ThemeSpacing.answer
    }
  }

  private func spacing(between subviews: Subviews) -> CGFloat {
    ThemeSpacing.answer * CGFloat(max(subviews.count - 1, 0))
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
