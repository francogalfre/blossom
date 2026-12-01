import SwiftUI

struct LogoPen {
  private(set) var path = Path()
  private var current = CGPoint.zero
  private var start = CGPoint.zero
  private var cubicControl: CGPoint?
  private var quadraticControl: CGPoint?
  private var isClosed = false

  mutating func draw(_ command: Character, reading reader: inout LogoPathReader) -> Bool {
    let origin = command.isLowercase ? current : .zero
    var nextCubicControl: CGPoint?
    var nextQuadraticControl: CGPoint?
    let wasClosed = isClosed
    isClosed = false
    if wasClosed, command != "M", command != "m", command != "Z", command != "z" {
      path.move(to: start)
    }
    switch command {
    case "M", "m":
      guard let point = reader.point(from: origin) else { return false }
      path.move(to: point)
      start = point
      current = point
    case "L", "l":
      guard let point = reader.point(from: origin) else { return false }
      line(to: point)
    case "H", "h":
      guard let x = reader.number() else { return false }
      line(to: CGPoint(x: origin.x + x, y: current.y))
    case "V", "v":
      guard let y = reader.number() else { return false }
      line(to: CGPoint(x: current.x, y: origin.y + y))
    case "C", "c":
      guard
        let first = reader.point(from: origin),
        let second = reader.point(from: origin),
        let end = reader.point(from: origin)
      else { return false }
      path.addCurve(to: end, control1: first, control2: second)
      nextCubicControl = second
      current = end
    case "S", "s":
      guard
        let second = reader.point(from: origin),
        let end = reader.point(from: origin)
      else { return false }
      path.addCurve(to: end, control1: reflection(of: cubicControl), control2: second)
      nextCubicControl = second
      current = end
    case "Q", "q":
      guard
        let control = reader.point(from: origin),
        let end = reader.point(from: origin)
      else { return false }
      path.addQuadCurve(to: end, control: control)
      nextQuadraticControl = control
      current = end
    case "T", "t":
      guard let end = reader.point(from: origin) else { return false }
      let control = reflection(of: quadraticControl)
      path.addQuadCurve(to: end, control: control)
      nextQuadraticControl = control
      current = end
    case "A", "a":
      guard
        let radiusX = reader.number(),
        let radiusY = reader.number(),
        let degrees = reader.number(),
        let isLarge = reader.flag(),
        let isSweeping = reader.flag(),
        let end = reader.point(from: origin)
      else { return false }
      let arc = LogoArc(
        radii: CGSize(width: radiusX, height: radiusY),
        rotation: degrees * .pi / 180,
        isLarge: isLarge,
        isSweeping: isSweeping
      )
      arc.add(to: &path, from: current, to: end)
      current = end
    case "Z", "z":
      path.closeSubpath()
      current = start
      isClosed = true
    default:
      return false
    }
    cubicControl = nextCubicControl
    quadraticControl = nextQuadraticControl
    return true
  }

  private mutating func line(to point: CGPoint) {
    path.addLine(to: point)
    current = point
  }

  private func reflection(of control: CGPoint?) -> CGPoint {
    guard let control else { return current }
    return CGPoint(x: 2 * current.x - control.x, y: 2 * current.y - control.y)
  }
}

extension LogoPathReader {
  fileprivate mutating func point(from origin: CGPoint) -> CGPoint? {
    guard let x = number(), let y = number() else { return nil }
    return CGPoint(x: origin.x + x, y: origin.y + y)
  }
}
