import SwiftUI

struct MarkShape: Shape {
  private static let drawingSide: CGFloat = 100
  private static let petalCount = 5
  private static let firstPetalAngle = Angle.degrees(36)
  private static let petal: Path = {
    var petal = Path()
    petal.move(to: CGPoint(x: 50, y: 53))
    petal.addCurve(
      to: CGPoint(x: 39, y: 21),
      control1: CGPoint(x: 41.5, y: 47),
      control2: CGPoint(x: 34.5, y: 33)
    )
    petal.addCurve(
      to: CGPoint(x: 50, y: 18),
      control1: CGPoint(x: 41, y: 15.5),
      control2: CGPoint(x: 46.5, y: 18)
    )
    petal.addCurve(
      to: CGPoint(x: 61, y: 21),
      control1: CGPoint(x: 53.5, y: 18),
      control2: CGPoint(x: 59, y: 15.5)
    )
    petal.addCurve(
      to: CGPoint(x: 50, y: 53),
      control1: CGPoint(x: 65.5, y: 33),
      control2: CGPoint(x: 58.5, y: 47)
    )
    petal.closeSubpath()
    return petal
  }()

  func path(in rect: CGRect) -> Path {
    let center = Self.drawingSide / 2
    var flower = Path()
    for index in 0..<Self.petalCount {
      let angle = Self.firstPetalAngle + .degrees(360) * Double(index) / Double(Self.petalCount)
      flower.addPath(
        Self.petal,
        transform: CGAffineTransform(translationX: center, y: center)
          .rotated(by: angle.radians)
          .translatedBy(x: -center, y: -center)
      )
    }
    return flower.applying(
      CGAffineTransform(translationX: rect.minX, y: rect.minY)
        .scaledBy(x: rect.width / Self.drawingSide, y: rect.height / Self.drawingSide)
    )
  }
}
