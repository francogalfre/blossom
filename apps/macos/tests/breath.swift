import Foundation
import Testing

@testable import Presentation

struct BreathTests {
  private let start = Date(timeIntervalSinceReferenceDate: 0)
  private let instants = stride(from: 0.0, through: 4.8, by: 0.05).map { $0 }

  @Test func aBreathStaysBetweenItsSmallestAndItsWhole() {
    for instant in instants {
      let breath = ThemeMotion.breath(at: start.addingTimeInterval(instant))

      #expect(breath.scale >= ThemeMotion.breathingScale - 0.0001)
      #expect(breath.scale <= 1.0001)
      #expect(breath.opacity >= ThemeOpacity.breathing - 0.0001)
      #expect(breath.opacity <= ThemeOpacity.shown + 0.0001)
    }
  }

  @Test func aBreathGoesFromItsSmallestToItsWholeInHalfACycle() {
    let smallest = ThemeMotion.breath(at: start)
    let whole = ThemeMotion.breath(at: start.addingTimeInterval(ThemeMotion.breathingHalfCycle))
    let again = ThemeMotion.breath(
      at: start.addingTimeInterval(ThemeMotion.breathingHalfCycle * 2))

    #expect(abs(smallest.scale - ThemeMotion.breathingScale) < 0.0001)
    #expect(abs(smallest.opacity - ThemeOpacity.breathing) < 0.0001)
    #expect(abs(whole.scale - 1) < 0.0001)
    #expect(abs(whole.opacity - ThemeOpacity.shown) < 0.0001)
    #expect(abs(again.scale - smallest.scale) < 0.0001)
  }
}
