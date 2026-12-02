import SwiftUI

struct ContrastColor<Style: ShapeStyle>: ShapeStyle {
  let standard: Style
  let increased: Style

  func resolve(in environment: EnvironmentValues) -> Style {
    environment.colorSchemeContrast == .increased ? increased : standard
  }
}
