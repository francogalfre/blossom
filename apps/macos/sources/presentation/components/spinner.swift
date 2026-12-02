import SwiftUI

struct SpinnerView: View {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var isTurning = false

  var body: some View {
    ZStack {
      Circle()
        .stroke(ThemeColors.statusTrack, lineWidth: ThemeSizes.statusStroke)
      Circle()
        .trim(from: 0, to: ThemeShapes.waitingArc)
        .stroke(
          ThemeColors.text,
          style: StrokeStyle(lineWidth: ThemeSizes.statusStroke, lineCap: .round)
        )
        .rotationEffect(ThemeShapes.twelveOClock + (isTurning ? ThemeShapes.fullTurn : .zero))
    }
    .padding(ThemeSizes.statusStroke / 2)
    .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
    .accessibilityHidden(true)
    .onAppear {
      guard let turning = ThemeMotion.waiting(reduceMotion: reduceMotion) else { return }
      withAnimation(turning) {
        isTurning = true
      }
    }
  }
}
