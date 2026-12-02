import SwiftUI

enum ThemeShapes {
  static let statusStroke = StrokeStyle(
    lineWidth: ThemeSizes.statusStroke,
    lineCap: .round,
    lineJoin: .round
  )
  static let workingArc = 0.25
  static let twelveOClock = Angle.degrees(-90)
  static let fullTurn = Angle.degrees(360)
  static let waitingArc = 0.35
  static let check = [
    [
      UnitPoint(x: 0.2, y: 0.54),
      UnitPoint(x: 0.42, y: 0.76),
      UnitPoint(x: 0.8, y: 0.28),
    ]
  ]
  static let cross = [
    [UnitPoint(x: 0.26, y: 0.26), UnitPoint(x: 0.74, y: 0.74)],
    [UnitPoint(x: 0.74, y: 0.26), UnitPoint(x: 0.26, y: 0.74)],
  ]
}
