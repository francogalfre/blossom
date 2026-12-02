import SwiftUI

public enum ThemeMotion {
  public static let requestArmingDwell: TimeInterval = 0.4
  public static let requestAnswerPause: TimeInterval = 0.5
  public static let peekRestDelay = pointerPace.restDelay
  public static let peekLeaveDelay = pointerPace.leaveDelay
  static let pointerPace = PointerPace.prompt
  static let toastHold: TimeInterval = 4
  static let pointedOutNoteHold: TimeInterval = 0.8
  static let cueHold: TimeInterval = 2
  static let pluginIndicatorInterval: TimeInterval = 60
  static let opening = ShapeSprings(
    widthDuration: 0.44,
    widthBounce: 0.25,
    heightDuration: 0.38,
    heightBounce: 0.22
  )
  static let closing = ShapeSprings(
    widthDuration: 0.3,
    widthBounce: 0,
    heightDuration: 0.26,
    heightBounce: 0
  )
  static let earArrival = opening
  static let earDeparture = closing
  static let peekArrival = opening
  static let peekDeparture = closing
  static let requestArrival = opening
  static let requestDeparture = closing
  static let commandArrival = opening
  static let commandDeparture = closing
  static let toastArrival = opening
  static let toastDeparture = closing
  static let overshootLimit: CGFloat = 12
  static let contentHiddenShare = 0.35
  static let contentEntryScale = 0.86
  static let pointedScale = 1.022
  static let pressedScale = 0.965
  static let breathingHalfCycle: TimeInterval = 1.2
  static let breathingScale = 0.84
  static let loopFrameInterval: TimeInterval = 1.0 / 30

  static func shape(_ kind: SurfaceKind, isArriving: Bool, reduceMotion: Bool) -> Animation? {
    guard !reduceMotion else { return nil }
    return .spring(isArriving ? kind.arrival.width : kind.departure.width)
  }

  static func height(of springs: ShapeSprings, reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(springs.height)
  }

  static func content(of kind: SurfaceKind, reduceMotion: Bool) -> AnyTransition {
    guard !reduceMotion else { return .opacity.animation(crossFade) }
    return .asymmetric(
      insertion: .opacity.combined(with: .scale(scale: contentEntryScale, anchor: .top))
        .animation(contentFade.delay(kind.arrival.widthDuration * contentHiddenShare)),
      removal: .opacity.animation(contentFade)
    )
  }

  static func compactContent(reduceMotion: Bool) -> AnyTransition {
    guard !reduceMotion else { return .opacity.animation(crossFade) }
    return .asymmetric(
      insertion: .opacity.animation(
        contentFade.delay(closing.widthDuration * (1 - contentHiddenShare))
      ),
      removal: .opacity.animation(contentFade)
    )
  }

  static func breath(at date: Date) -> Breath {
    let cycle = breathingHalfCycle * 2
    let turn = date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: cycle) / cycle
    let fullness = (1 - cos(turn * 2 * .pi)) / 2
    return Breath(
      scale: breathingScale + (1 - breathingScale) * fullness,
      opacity: ThemeOpacity.breathing + (ThemeOpacity.shown - ThemeOpacity.breathing) * fullness
    )
  }

  static func stripContent(reduceMotion: Bool) -> AnyTransition {
    guard !reduceMotion else { return .opacity.animation(crossFade) }
    return .asymmetric(
      insertion: .opacity.animation(
        contentFade.delay(closing.widthDuration * (1 - contentHiddenShare))
      ),
      removal: .opacity.animation(
        contentFade.delay(opening.widthDuration * contentHiddenShare)
      )
    )
  }

  static func pointedButton(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(pointedButtonSpring)
  }

  static func press(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : .spring(pressSpring)
  }

  static func pointedOutNote(reduceMotion: Bool) -> Animation? {
    reduceMotion ? nil : contentFade
  }

  static func waitingTurn(at date: Date) -> Angle {
    let turn = date.timeIntervalSinceReferenceDate.truncatingRemainder(
      dividingBy: waitingTurnDuration)
    return ThemeShapes.fullTurn * (turn / waitingTurnDuration)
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

  private static let waitingTurnDuration: TimeInterval = 1
  private static let pointedButtonSpring = Spring(duration: 0.2, bounce: 0.2)
  private static let pressSpring = Spring(duration: 0.12, bounce: 0)
  private static let contentFade = Animation.easeInOut(duration: 0.15)
  private static let crossFade = Animation.easeInOut(duration: 0.1)
  private static let digitRollDuration: TimeInterval = 0.3
  private static let digitRollCurve = Animation.smooth(duration: digitRollDuration)
}
