import SwiftUI

struct BreathingModifier: ViewModifier {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.isInSight) private var isInSight

  func body(content: Content) -> some View {
    if reduceMotion {
      content
    } else {
      TimelineView(
        .animation(minimumInterval: ThemeMotion.loopFrameInterval, paused: !isInSight)
      ) { context in
        let breath = ThemeMotion.breath(at: context.date)
        content
          .scaleEffect(breath.scale)
          .opacity(breath.opacity)
      }
    }
  }
}

extension View {
  func breathing() -> some View {
    modifier(BreathingModifier())
  }
}
