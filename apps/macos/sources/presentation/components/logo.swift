import SwiftUI

struct LogoShape: Shape {
  let outline: LogoOutline

  func path(in rect: CGRect) -> Path {
    outline.path.applying(
      CGAffineTransform(translationX: rect.minX, y: rect.minY)
        .scaledBy(
          x: rect.width / LogoOutline.box.width,
          y: rect.height / LogoOutline.box.height
        )
    )
  }
}
