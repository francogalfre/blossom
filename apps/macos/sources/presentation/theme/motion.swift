import SwiftUI

public enum ThemeMotion {
  public static let requestArmingDwell: TimeInterval = 0.4
  public static let requestAnswerPause: TimeInterval = 0.5

  static func ear(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: earResponse, dampingFraction: 0.8)
  }

  static func earContent(reduceMotion: Bool) -> AnyTransition {
    guard !reduceMotion else { return .opacity.animation(crossFade) }
    return .asymmetric(
      insertion: .opacity.animation(contentFade.delay(earResponse)),
      removal: .opacity.animation(contentFade)
    )
  }

  static func request(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : requestSpring
  }

  static func requestContent(reduceMotion: Bool) -> AnyTransition {
    .opacity.animation(reduceMotion ? crossFade : requestSpring)
  }

  private static let earResponse: TimeInterval = 0.35
  private static let requestSpring = Animation.spring(response: 0.4, dampingFraction: 0.8)
  private static let contentFade = Animation.easeInOut(duration: 0.15)
  private static let crossFade = Animation.easeInOut(duration: 0.1)
}
