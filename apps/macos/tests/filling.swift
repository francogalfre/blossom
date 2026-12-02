import CoreGraphics
import Testing

@testable import Platform

@MainActor
struct ScreenFillingTests {
  private let builtIn = CGRect(x: 0, y: 0, width: 1512, height: 982)
  private let external = CGRect(x: 1512, y: -200, width: 2560, height: 1440)

  @Test func aWindowAsLargeAsAScreenAndOnItFillsIt() {
    #expect(
      ScreenFilling.fillsAScreen(windowFrames: [external], screenFrames: [builtIn, external]))
  }

  @Test func aWindowThatLeavesAnyOfTheScreenDoesNotFillIt() {
    let zoomed = CGRect(x: 0, y: 33, width: 1512, height: 949)
    let sliding = CGRect(x: 1, y: 0, width: 1512, height: 982)

    #expect(!ScreenFilling.fillsAScreen(windowFrames: [zoomed, sliding], screenFrames: [builtIn]))
  }

  @Test func withThePreferenceOffNothingIsPolled() {
    var reports: [Bool] = []
    let filling = ScreenFilling { reports.append($0) }

    filling.follow(isCounted: false, canBeSeen: true)

    #expect(!filling.isPolling)
    #expect(reports.isEmpty)
  }

  @Test func turningThePreferenceOffStopsThePolling() {
    let filling = ScreenFilling { _ in }
    filling.follow(isCounted: true, canBeSeen: true)

    #expect(filling.isPolling)

    filling.follow(isCounted: false, canBeSeen: true)

    #expect(!filling.isPolling)
  }

  @Test func whileTheNotchCannotBeSeenNothingIsPolled() {
    let filling = ScreenFilling { _ in }
    filling.follow(isCounted: true, canBeSeen: true)

    filling.follow(isCounted: true, canBeSeen: false)

    #expect(!filling.isPolling)
  }
}
