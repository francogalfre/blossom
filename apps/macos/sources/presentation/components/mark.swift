import SwiftUI

struct MarkShape: Shape {
  private static let drawingSide: CGFloat = 100
  private static let start = CGPoint(x: 13.38, y: 93.25)
  private static let curves: [(control1: CGPoint, control2: CGPoint, end: CGPoint)] = [
    (CGPoint(x: 12.3, y: 92.75), CGPoint(x: 11.06, y: 91.59), CGPoint(x: 10.64, y: 90.67)),
    (CGPoint(x: 7.9, y: 84.65), CGPoint(x: 7.46, y: 67.32), CGPoint(x: 9.76, y: 56.21)),
    (CGPoint(x: 11.41, y: 48.29), CGPoint(x: 14.7, y: 39.62), CGPoint(x: 18.55, y: 33.04)),
    (CGPoint(x: 22.23, y: 26.75), CGPoint(x: 30.45, y: 18.61), CGPoint(x: 36.94, y: 14.79)),
    (CGPoint(x: 45.47, y: 9.79), CGPoint(x: 57.21, y: 6.55), CGPoint(x: 66.87, y: 6.54)),
    (CGPoint(x: 75.01, y: 6.53), CGPoint(x: 75.69, y: 7.68), CGPoint(x: 73.6, y: 17.96)),
    (CGPoint(x: 72.23, y: 24.69), CGPoint(x: 72.18, y: 25.52), CGPoint(x: 73.12, y: 25.15)),
    (CGPoint(x: 73.7, y: 24.91), CGPoint(x: 77.17, y: 23.71), CGPoint(x: 80.82, y: 22.48)),
    (CGPoint(x: 91.11, y: 19.02), CGPoint(x: 92.4, y: 20.3), CGPoint(x: 92.34, y: 33.99)),
    (CGPoint(x: 92.23, y: 59.32), CGPoint(x: 79.33, y: 78.44), CGPoint(x: 55.91, y: 87.99)),
    (CGPoint(x: 45.36, y: 92.29), CGPoint(x: 38.89, y: 93.59), CGPoint(x: 26.47, y: 93.88)),
    (CGPoint(x: 17.94, y: 94.09), CGPoint(x: 14.9, y: 93.94), CGPoint(x: 13.38, y: 93.25)),
  ]
  private static let petal: Path = {
    var petal = Path()
    petal.move(to: start)
    for curve in curves {
      petal.addCurve(to: curve.end, control1: curve.control1, control2: curve.control2)
    }
    petal.closeSubpath()
    return petal
  }()

  func path(in rect: CGRect) -> Path {
    Self.petal.applying(
      CGAffineTransform(translationX: rect.minX, y: rect.minY)
        .scaledBy(x: rect.width / Self.drawingSide, y: rect.height / Self.drawingSide)
    )
  }
}
