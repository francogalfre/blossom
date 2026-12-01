import SwiftUI

struct SidesLayout: Layout {
  let notchWidth: CGFloat
  let sideLimit: CGFloat

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let ideals = subviews.map { $0.sizeThatFits(.unspecified) }
    return CGSize(
      width: sideWidth(of: ideals) * 2 + notchWidth,
      height: proposal.height ?? ideals.map(\.height).max() ?? 0
    )
  }

  func placeSubviews(
    in bounds: CGRect,
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout ()
  ) {
    let side = sideWidth(of: subviews.map { $0.sizeThatFits(.unspecified) })
    let sideProposal = ProposedViewSize(width: side, height: bounds.height)
    for (index, subview) in subviews.enumerated() {
      let isLeading = index == subviews.startIndex
      subview.place(
        at: CGPoint(x: isLeading ? bounds.minX + side : bounds.maxX - side, y: bounds.midY),
        anchor: isLeading ? .trailing : .leading,
        proposal: sideProposal
      )
    }
  }

  private func sideWidth(of ideals: [CGSize]) -> CGFloat {
    min(ideals.map(\.width).max() ?? 0, sideLimit)
  }
}
