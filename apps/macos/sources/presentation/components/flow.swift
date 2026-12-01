import SwiftUI

struct FlowLayout: Layout {
  let spacing: CGFloat

  func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
    let lines = lines(of: subviews, within: proposal.width ?? .infinity)
    let width = lines.map(\.width).max() ?? 0
    let height = lines.map(\.height).reduce(0, +) + spacing * CGFloat(max(lines.count - 1, 0))
    return CGSize(width: width, height: height)
  }

  func placeSubviews(
    in bounds: CGRect,
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout ()
  ) {
    var top = bounds.minY
    for line in lines(of: subviews, within: bounds.width) {
      var leading = bounds.minX
      for index in line.indices {
        let size = subviews[index].sizeThatFits(.unspecified)
        let width = min(size.width, bounds.width)
        subviews[index].place(
          at: CGPoint(x: leading, y: top + (line.height - size.height) / 2),
          proposal: ProposedViewSize(width: width, height: size.height)
        )
        leading += width + spacing
      }
      top += line.height + spacing
    }
  }

  private func lines(of subviews: Subviews, within width: CGFloat) -> [FlowLine] {
    var lines: [FlowLine] = []
    for index in subviews.indices {
      let size = subviews[index].sizeThatFits(.unspecified)
      let fitting = min(size.width, width)
      if let last = lines.last, last.width + spacing + fitting <= width {
        lines[lines.count - 1].indices.append(index)
        lines[lines.count - 1].width += spacing + fitting
        lines[lines.count - 1].height = max(last.height, size.height)
      } else {
        lines.append(FlowLine(indices: [index], width: fitting, height: size.height))
      }
    }
    return lines
  }
}

private struct FlowLine {
  var indices: [Int]
  var width: CGFloat
  var height: CGFloat
}
