import SwiftUI

public enum ThemeMotion {
  public static let requestArmingDwell: TimeInterval = 0.4
  public static let requestAnswerPause: TimeInterval = 0.5
  public static let peekRestDelay: TimeInterval = 0.15
  public static let peekLeaveDelay: TimeInterval = 0.3
  static let toastHold: TimeInterval = 4
  static let pointedOutNoteHold: TimeInterval = 0.8
  static let cueHold: TimeInterval = 2
  static let pluginIndicatorInterval: TimeInterval = 60

  static func ear(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: earResponse, dampingFraction: 0.8)
  }

  static func earContent(reduceMotion: Bool) -> AnyTransition {
    content(settlingAfter: earResponse, reduceMotion: reduceMotion)
  }

  static func request(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: requestResponse, dampingFraction: 0.8)
  }

  static func requestContent(reduceMotion: Bool) -> AnyTransition {
    content(settlingAfter: requestResponse, reduceMotion: reduceMotion)
  }

  static func toast(isArriving: Bool, reduceMotion: Bool) -> Animation? {
    guard !reduceMotion else { return nil }
    return isArriving
      ? .spring(response: toastResponse, dampingFraction: 0.82)
      : .easeOut(duration: 0.2)
  }

  static func toastContent(reduceMotion: Bool) -> AnyTransition {
    content(settlingAfter: toastResponse, reduceMotion: reduceMotion)
  }

  static func pointedOutNote(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : contentFade
  }

  static func waiting(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .linear(duration: waitingTurn).repeatForever(autoreverses: false)
  }

  static func peek(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: peekResponse, dampingFraction: 0.85)
  }

  static func peekContent(reduceMotion: Bool) -> AnyTransition {
    content(settlingAfter: peekResponse, reduceMotion: reduceMotion)
  }

  static func command(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(response: commandResponse, dampingFraction: 0.9)
  }

  static func commandContent(reduceMotion: Bool) -> AnyTransition {
    content(settlingAfter: commandResponse, reduceMotion: reduceMotion)
  }

  static var crossFadeFill: AnyTransition {
    .asymmetric(insertion: .identity, removal: .opacity.animation(crossFade))
  }

  static var crossFadeMask: AnyTransition {
    .asymmetric(
      insertion: .opacity.animation(crossFade),
      removal: .modifier(
        active: HoldModifier(animatableData: 1),
        identity: HoldModifier(animatableData: 0)
      )
      .animation(crossFade)
    )
  }

  static func digitRoll(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : digitRollCurve
  }

  static func digitTransition(towards value: Double?, reduceMotion: Bool) -> ContentTransition {
    guard !reduceMotion else { return .identity }
    return value.map { .numericText(value: $0) } ?? .numericText()
  }

  private static let earResponse: TimeInterval = 0.35
  private static let requestResponse: TimeInterval = 0.4
  private static let toastResponse: TimeInterval = 0.4
  private static let peekResponse: TimeInterval = 0.35
  private static let commandResponse: TimeInterval = 0.3
  private static let waitingTurn: TimeInterval = 1
  private static let contentFade = Animation.easeInOut(duration: 0.15)
  private static let crossFade = Animation.easeInOut(duration: 0.1)
  private static let digitRollDuration: TimeInterval = 0.3
  private static let digitRollCurve = Animation.smooth(duration: digitRollDuration)

  private static func content(
    settlingAfter response: TimeInterval,
    reduceMotion: Bool
  ) -> AnyTransition {
    guard !reduceMotion else { return .opacity.animation(crossFade) }
    return .asymmetric(
      insertion: .opacity.animation(contentFade.delay(response)),
      removal: .opacity.animation(contentFade)
    )
  }
}
