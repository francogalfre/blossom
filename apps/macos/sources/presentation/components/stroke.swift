import SwiftUI

struct StatusStrokeShape: Shape {
  let strokes: [[UnitPoint]]

  func path(in rect: CGRect) -> Path {
    var path = Path()
    for stroke in strokes {
      let points = stroke.map { point in
        CGPoint(x: rect.minX + point.x * rect.width, y: rect.minY + point.y * rect.height)
      }
      path.addLines(points)
    }
    return path
  }
}
