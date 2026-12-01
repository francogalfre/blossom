import SwiftUI

struct ContourShape: Shape {
  let radius: CGFloat
  let notch: CGSize
  var carvedDepth: CGFloat

  var animatableData: CGFloat {
    get { carvedDepth }
    set { carvedDepth = newValue }
  }

  func path(in rect: CGRect) -> Path {
    let carveTop = max(rect.minY + notch.height, rect.maxY - carvedDepth)
    guard carvedDepth > 0, notch.width < rect.width, carveTop < rect.maxY else {
      return UnevenRoundedRectangle(bottomLeadingRadius: radius, bottomTrailingRadius: radius)
        .path(in: rect)
    }
    let column = rect.minX + notch.width
    var path = Path()
    path.move(to: CGPoint(x: rect.minX, y: rect.minY))
    path.addLine(to: CGPoint(x: rect.maxX, y: rect.minY))
    path.addArc(
      tangent1End: CGPoint(x: rect.maxX, y: rect.maxY),
      tangent2End: CGPoint(x: column, y: rect.maxY),
      radius: radius
    )
    path.addArc(
      tangent1End: CGPoint(x: column, y: rect.maxY),
      tangent2End: CGPoint(x: column, y: carveTop),
      radius: min(radius, rect.maxY - carveTop)
    )
    path.addLine(to: CGPoint(x: column, y: carveTop))
    path.addArc(
      tangent1End: CGPoint(x: rect.minX, y: carveTop),
      tangent2End: CGPoint(x: rect.minX, y: rect.minY),
      radius: radius
    )
    path.closeSubpath()
    return path
  }
}
