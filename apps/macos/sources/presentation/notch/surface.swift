import SwiftUI

struct SurfaceView: View {
  let radius: CGFloat
  let notch: CGSize
  let carvedDepth: CGFloat
  let crossFade: AnyTransition
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    GeometryReader { geometry in
      ContourShape(radius: radius, notch: notch, carvedDepth: carvedDepth)
        .fill(ThemeColors.notch)
        .frame(width: geometry.size.width, height: geometry.size.height)
        .crossFading(
          at: [geometry.size.width, geometry.size.height, radius, carvedDepth],
          with: crossFade,
          reduceMotion: reduceMotion
        )
    }
  }
}
