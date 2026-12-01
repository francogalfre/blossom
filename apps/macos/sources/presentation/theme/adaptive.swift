import SwiftUI

struct AdaptiveColor: ShapeStyle {
  let dark: Color
  let light: Color

  func resolve(in environment: EnvironmentValues) -> Color {
    environment.colorScheme == .dark ? dark : light
  }
}
