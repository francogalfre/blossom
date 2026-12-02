import CoreGraphics
import SwiftUI
import Testing

@testable import Presentation

struct SurfaceMotionTests {
  private static let kinds: [SurfaceKind] = [.ear, .peek, .request, .command, .toast]
  private let instants = stride(from: 0.0, through: 1.5, by: 1.0 / 240).map { $0 }

  @Test(arguments: kinds)
  func theHeightSettlesBeforeTheWidth(kind: SurfaceKind) {
    for springs in [kind.arrival, kind.departure] {
      #expect(springs.height.settlingDuration < springs.width.settlingDuration)
    }
  }

  @Test(arguments: kinds)
  func aShapeLeavesFasterThanItArrivesAndWithoutBouncing(kind: SurfaceKind) {
    #expect(kind.departure.widthDuration < kind.arrival.widthDuration)
    #expect(kind.departure.heightDuration < kind.arrival.heightDuration)
    #expect(kind.departure.widthBounce == 0)
    #expect(kind.departure.heightBounce == 0)
    #expect(kind.arrival.widthBounce > 0)
    #expect(kind.arrival.heightBounce > 0)
  }

  @Test(arguments: kinds)
  func anArrivalAcrossTheWholeCanvasOvershootsLessThanTheLimit(kind: SurfaceKind) {
    let edges = [
      (kind.arrival.width, ThemeSizes.canvas.width / 2),
      (kind.arrival.height, ThemeSizes.canvas.height),
    ]

    for (spring, distance) in edges {
      let farthest = instants.map { spring.value(target: distance, time: $0) }.max() ?? 0

      #expect(farthest > distance)
      #expect(farthest - distance < ThemeMotion.overshootLimit)
    }
  }

  @Test(arguments: kinds)
  func aShapeThatLeavesNeverPassesItsEnd(kind: SurfaceKind) {
    let distance = -ThemeSizes.canvas.height

    for spring in [kind.departure.width, kind.departure.height] {
      let nearest = instants.map { spring.value(target: distance, time: $0) }.min() ?? 0

      #expect(nearest >= distance)
    }
  }

  @Test func anEdgeThatGrowsIsHeldWithinTheLimitPastItsTarget() {
    let travel = EdgeTravel(target: 32).heading(to: 228)

    #expect(travel.isOutward)
    #expect(travel.limit(120) == 120)
    #expect(travel.limit(235) == 235)
    #expect(travel.limit(298) == 228 + ThemeMotion.overshootLimit)
  }

  @Test func anEdgeThatShrinksNeverPassesItsTarget() {
    let travel = EdgeTravel(target: 228).heading(to: 32)

    #expect(!travel.isOutward)
    #expect(travel.limit(200) == 200)
    #expect(travel.limit(300) == 300)
    #expect(travel.limit(28) == 32)
  }

  @Test func aReversalKeepsWhatIsDrawnBetweenTheTwoTargets() {
    let opening = EdgeTravel(target: 32).heading(to: 228)
    let reversed = opening.heading(to: 32)

    for drawn in stride(from: CGFloat(32), through: 240, by: 4) {
      #expect(reversed.limit(drawn) == drawn)
    }
  }
}
