import SwiftUI

enum ThemeMotion {
  static func ear(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: 0.35, dampingFraction: 0.8)
  }

  static func request(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : requestSpring
  }

  static func requestContent(reduceMotion: Bool) -> AnyTransition {
    .opacity.animation(reduceMotion ? crossFade : requestSpring)
  }

  private static let requestSpring = Animation.spring(response: 0.4, dampingFraction: 0.8)
  private static let crossFade = Animation.easeInOut(duration: 0.1)
}
