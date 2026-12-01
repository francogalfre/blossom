import SwiftUI

struct OutlineShape: Shape {
  let radius: CGFloat
  let notch: CGSize?

  func path(in rect: CGRect) -> Path {
    guard let notch, notch.width < rect.width, notch.height < rect.height else {
      return UnevenRoundedRectangle(bottomLeadingRadius: radius, bottomTrailingRadius: radius)
        .path(in: rect)
    }
    let column = rect.minX + notch.width
    let strip = rect.minY + notch.height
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
      tangent2End: CGPoint(x: column, y: strip),
      radius: radius
    )
    path.addLine(to: CGPoint(x: column, y: strip))
    path.addArc(
      tangent1End: CGPoint(x: rect.minX, y: strip),
      tangent2End: CGPoint(x: rect.minX, y: rect.minY),
      radius: radius
    )
    path.closeSubpath()
    return path
  }
}
