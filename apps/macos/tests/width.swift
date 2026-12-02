import Foundation
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct LiveTimeWidthTests {
  private let beginning = Date(timeIntervalSinceReferenceDate: 0)

  @Test func theTimeOfLiveKeepsItsWidthUntilItGainsADigit() {
    let sameDigits = [61, 75, 119, 342, 599].map { width(after: $0) }
    let moreDigits = width(after: 600)

    #expect(Set(sameDigits).count == 1)
    #expect(moreDigits > sameDigits[0])
  }

  private func width(after seconds: TimeInterval) -> CGFloat {
    let clock = ElapsedView.clock(from: beginning, to: beginning.addingTimeInterval(seconds))
    let renderer = ImageRenderer(
      content: Text(verbatim: clock)
        .font(ThemeTypography.liveMeasure)
        .monospacedDigit()
        .fixedSize()
    )
    return renderer.nsImage?.size.width ?? 0
  }
}
