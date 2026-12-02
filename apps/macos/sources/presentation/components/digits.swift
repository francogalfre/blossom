import SwiftUI

struct RollingDigits<Value: Equatable>: ViewModifier {
  let value: Value
  let direction: Double?
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  func body(content: Content) -> some View {
    content
      .monospacedDigit()
      .contentTransition(
        ThemeMotion.digitTransition(towards: direction, reduceMotion: reduceMotion)
      )
      .animation(ThemeMotion.digitRoll(reduceMotion: reduceMotion), value: value)
  }
}

extension View {
  func rollingDigits(_ count: Double) -> some View {
    modifier(RollingDigits(value: count, direction: count))
  }

  func rollingDigits(_ text: String) -> some View {
    modifier(RollingDigits(value: text, direction: nil))
  }
}
