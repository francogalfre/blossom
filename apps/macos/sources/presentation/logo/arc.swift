import SwiftUI

struct LogoArc {
  let radii: CGSize
  let rotation: CGFloat
  let isLarge: Bool
  let isSweeping: Bool

  func add(to path: inout Path, from start: CGPoint, to end: CGPoint) {
    guard start != end else { return }
    guard radii.width != 0, radii.height != 0 else {
      path.addLine(to: end)
      return
    }
    let cosine = cos(rotation)
    let sine = sin(rotation)
    let halfX = (start.x - end.x) / 2
    let halfY = (start.y - end.y) / 2
    let turnedX = cosine * halfX + sine * halfY
    let turnedY = -sine * halfX + cosine * halfY
    let stretch = max(
      1,
      (turnedX * turnedX / (radii.width * radii.width)
        + turnedY * turnedY / (radii.height * radii.height)).squareRoot()
    )
    let radiusX = abs(radii.width) * stretch
    let radiusY = abs(radii.height) * stretch
    let spread = radiusX * radiusX * turnedY * turnedY + radiusY * radiusY * turnedX * turnedX
    let distance = max(0, (radiusX * radiusX * radiusY * radiusY - spread) / spread).squareRoot()
    let side: CGFloat = isLarge == isSweeping ? -1 : 1
    let centerX = side * distance * radiusX * turnedY / radiusY
    let centerY = -side * distance * radiusY * turnedX / radiusX
    let startAngle = atan2((turnedY - centerY) / radiusY, (turnedX - centerX) / radiusX)
    let endAngle = atan2((-turnedY - centerY) / radiusY, (-turnedX - centerX) / radiusX)
    let ellipseValues = [radiusX, radiusY, centerX, centerY, startAngle, endAngle]
    guard ellipseValues.allSatisfy(\.isFinite) else {
      path.addLine(to: end)
      return
    }
    var sweep = endAngle - startAngle
    if isSweeping, sweep < 0 {
      sweep += 2 * .pi
    } else if !isSweeping, sweep > 0 {
      sweep -= 2 * .pi
    }
    let ellipse = CGAffineTransform(
      translationX: cosine * centerX - sine * centerY + (start.x + end.x) / 2,
      y: sine * centerX + cosine * centerY + (start.y + end.y) / 2
    )
    .rotated(by: rotation)
    .scaledBy(x: radiusX, y: radiusY)
    path.addArc(
      center: .zero,
      radius: 1,
      startAngle: .radians(startAngle),
      endAngle: .radians(startAngle + sweep),
      clockwise: sweep < 0,
      transform: ellipse
    )
  }
}
