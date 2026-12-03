import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct RollingDigitsTests {
  private let beginning = Date(timeIntervalSince1970: 1_000)

  @Test func digitsRollWithTheCurveOfTheThemeAndNotWithReduceMotion() {
    #expect(ThemeMotion.digitRoll(reduceMotion: false) != nil)
    #expect(ThemeMotion.digitRoll(reduceMotion: true) == nil)
    #expect(ThemeMotion.digitTransition(towards: 3, reduceMotion: false) == .numericText(value: 3))
    #expect(ThemeMotion.digitTransition(towards: nil, reduceMotion: false) == .numericText())
    #expect(ThemeMotion.digitTransition(towards: 3, reduceMotion: true) == .identity)
  }

  @Test func theModifierGivesWhatItWrapsTheNumericTransitionAndNothingWithReduceMotion() {
    #expect(transition(underReduceMotion: false) == .numericText(value: 42))
    #expect(transition(underReduceMotion: true) == .identity)
  }

  @Test func theEarRollsOnlyWhenTheMinutesChange() {
    let rolled = { (seconds: TimeInterval, onlyMinutes: Bool) in
      ElapsedView.rolled(
        from: beginning, to: beginning + seconds, rollsOnlyMinutes: onlyMinutes)
    }

    #expect(rolled(61, true) == rolled(119, true))
    #expect(rolled(119, true) != rolled(120, true))
    #expect(rolled(61, false) != rolled(62, false))
  }

  @Test func aCountKeepsItsWidthWhenADigitChanges() {
    #expect(width(of: count(completed: 111)) == width(of: count(completed: 888)))
    #expect(width(of: clock(seconds: 71)) == width(of: clock(seconds: 488)))
    #expect(width(of: bare("1:11")) != width(of: bare("8:08")))
  }

  private func transition(underReduceMotion reduceMotion: Bool) -> ContentTransition? {
    var seen: ContentTransition?
    let renderer = ImageRenderer(
      content: TransitionProbe { seen = $0 }
        .rollingDigits(42)
        .environment(\._accessibilityReduceMotion, reduceMotion)
    )
    _ = renderer.cgImage
    return seen
  }

  private func count(completed: UInt64) -> some View {
    ProgressCountView(
      progress: SessionProgress(completed: completed, total: 999, fraction: 0.5)
    )
    .font(ThemeTypography.body)
  }

  private func clock(seconds: TimeInterval) -> some View {
    Text(verbatim: ElapsedView.clock(from: beginning, to: beginning + seconds))
      .font(ThemeTypography.body)
      .rollingDigits(seconds)
  }

  private func bare(_ text: String) -> some View {
    Text(verbatim: text)
      .font(ThemeTypography.body)
  }

  private func width(of view: some View) -> CGFloat {
    NSHostingView(rootView: view.fixedSize()).fittingSize.width
  }
}

private struct TransitionProbe: View {
  let seen: (ContentTransition) -> Void
  @Environment(\.contentTransition) private var transition

  var body: some View {
    seen(transition)
    return Color.clear
  }
}
