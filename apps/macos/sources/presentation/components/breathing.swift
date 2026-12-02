import SwiftUI

struct BreathingModifier: ViewModifier {
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  func body(content: Content) -> some View {
    if reduceMotion {
      content
    } else {
      TimelineView(.animation) { context in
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
