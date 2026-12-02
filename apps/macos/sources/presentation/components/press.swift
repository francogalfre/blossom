import SwiftUI

struct PressStyle: ButtonStyle {
  func makeBody(configuration: Configuration) -> some View {
    PressedLabelView(configuration: configuration)
  }
}

extension ButtonStyle where Self == PressStyle {
  static var pressing: PressStyle {
    PressStyle()
  }
}

private struct PressedLabelView: View {
  let configuration: ButtonStyleConfiguration
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.isEnabled) private var isEnabled
  @State private var isUnderThePointer = false

  var body: some View {
    configuration.label
      .scaleEffect(scale)
      .opacity(configuration.isPressed ? ThemeOpacity.pressed : ThemeOpacity.shown)
      .animation(ThemeMotion.press(reduceMotion: reduceMotion), value: configuration.isPressed)
      .animation(ThemeMotion.pointedButton(reduceMotion: reduceMotion), value: isUnderThePointer)
      .onHover { isUnderThePointer = $0 }
  }

  private var scale: CGFloat {
    guard !reduceMotion, isEnabled else { return 1 }
    if configuration.isPressed {
      return ThemeMotion.pressedScale
    }
    return isUnderThePointer ? ThemeMotion.pointedScale : 1
  }
}
