import SwiftUI

struct SpinnerView: View {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.isInSight) private var isInSight

  var body: some View {
    TimelineView(
      .animation(minimumInterval: ThemeMotion.loopFrameInterval, paused: reduceMotion || !isInSight)
    ) { context in
      ZStack {
        Circle()
          .stroke(ThemeColors.statusTrack, lineWidth: ThemeSizes.statusStroke)
        Circle()
          .trim(from: 0, to: ThemeShapes.waitingArc)
          .stroke(
            ThemeColors.text,
            style: StrokeStyle(lineWidth: ThemeSizes.statusStroke, lineCap: .round)
          )
          .rotationEffect(
            ThemeShapes.twelveOClock
              + (reduceMotion ? .zero : ThemeMotion.waitingTurn(at: context.date))
          )
      }
    }
    .padding(ThemeSizes.statusStroke / 2)
    .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
    .accessibilityHidden(true)
  }
}
