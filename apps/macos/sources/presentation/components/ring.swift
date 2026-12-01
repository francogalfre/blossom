import SwiftUI

struct RingView: View {
  let fraction: Double

  var body: some View {
    ZStack {
      Circle()
        .stroke(ThemeColors.ringTrack, lineWidth: ThemeSizes.ringStroke)
      Circle()
        .trim(from: 0, to: fraction)
        .stroke(
          ThemeColors.text,
          style: StrokeStyle(lineWidth: ThemeSizes.ringStroke, lineCap: .round)
        )
        .rotationEffect(ThemeShapes.twelveOClock)
    }
    .padding(ThemeSizes.ringStroke / 2)
    .accessibilityHidden(true)
  }
}
