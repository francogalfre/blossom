import SwiftUI

struct SurfaceView: View {
  let radius: CGFloat
  let crossFade: AnyTransition
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    GeometryReader { geometry in
      UnevenRoundedRectangle(bottomLeadingRadius: radius, bottomTrailingRadius: radius)
        .fill(ThemeColors.notch)
        .frame(width: geometry.size.width, height: geometry.size.height)
        .crossFading(
          at: [geometry.size.width, geometry.size.height, radius],
          with: crossFade,
          reduceMotion: reduceMotion
        )
    }
  }
}
