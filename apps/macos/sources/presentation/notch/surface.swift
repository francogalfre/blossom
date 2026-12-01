import SwiftUI

struct SurfaceView: View {
  let radius: CGFloat
  let notch: CGSize?
  let crossFade: AnyTransition
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    GeometryReader { geometry in
      ContourShape(radius: radius, notch: notch)
        .fill(ThemeColors.notch)
        .frame(width: geometry.size.width, height: geometry.size.height)
        .crossFading(
          at: [geometry.size.width, geometry.size.height, radius, notch?.width ?? 0],
          with: crossFade,
          reduceMotion: reduceMotion
        )
    }
  }
}
