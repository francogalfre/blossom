import CoreGraphics
import Testing

@testable import Platform

struct NotchGeometryTests {
  private let screenFrame = CGRect(x: 0, y: 0, width: 1512, height: 982)

  @Test func measuresTheHardwareNotchBetweenTheAuxiliaryAreas() {
    let geometry = NotchGeometry(
      screenFrame: screenFrame,
      safeAreaTop: 38,
      leftAreaWidth: 663,
      rightAreaWidth: 663,
      menuBarHeight: 24,
      virtualWidth: 190
    )

    #expect(geometry.frame == CGRect(x: 663, y: 944, width: 186, height: 38))
    #expect(geometry.sideSpace == 663)
  }

  @Test func makesAVirtualNotchAsTallAsTheMenuBarOnScreensWithoutOne() {
    let geometry = NotchGeometry(
      screenFrame: screenFrame,
      safeAreaTop: 0,
      leftAreaWidth: 0,
      rightAreaWidth: 0,
      menuBarHeight: 24,
      virtualWidth: 190
    )

    #expect(geometry.frame == CGRect(x: 661, y: 958, width: 190, height: 24))
    #expect(geometry.sideSpace == 661)
  }

  @Test func theMenuBarIsOnePointLessThanWhatTheScreenShows() {
    let height = NotchGeometry.menuBarHeight(shown: 25, statusBarThickness: 22)

    #expect(height == 24)
  }

  @Test func aMenuBarThatHidesIsTakenAsThinAsTheStatusBar() {
    let height = NotchGeometry.menuBarHeight(shown: 0, statusBarThickness: 22)

    #expect(height == 22)
  }

  @Test func aMenuBarThatHidesKeepsTheHeightLastMeasuredOnItsScreen() {
    var heights = MenuBarHeights()
    let builtIn = MenuBarHeights.Screen(displayIdentifier: 1, width: 1512, height: 982, scale: 2)

    #expect(heights.height(shown: 25, statusBarThickness: 22, on: builtIn) == 24)
    #expect(heights.height(shown: 0, statusBarThickness: 22, on: builtIn) == 24)
  }

  @Test func aMenuBarThatHidesOnAScreenNeverMeasuredIsAsThinAsTheStatusBar() {
    var heights = MenuBarHeights()
    let builtIn = MenuBarHeights.Screen(displayIdentifier: 1, width: 1512, height: 982, scale: 2)
    let external = MenuBarHeights.Screen(displayIdentifier: 2, width: 2560, height: 1440, scale: 1)
    _ = heights.height(shown: 25, statusBarThickness: 22, on: builtIn)

    #expect(heights.height(shown: 0, statusBarThickness: 22, on: external) == 22)
  }

  @Test func aScreenWithAnotherSizeOrScaleIsMeasuredAgain() {
    var heights = MenuBarHeights()
    let builtIn = MenuBarHeights.Screen(displayIdentifier: 1, width: 1512, height: 982, scale: 2)
    let scaledDown = MenuBarHeights.Screen(
      displayIdentifier: 1, width: 1800, height: 1169, scale: 2)
    _ = heights.height(shown: 25, statusBarThickness: 22, on: builtIn)

    #expect(heights.height(shown: 0, statusBarThickness: 22, on: scaledDown) == 22)
  }

  @Test func theLatestMeasureOfAScreenIsTheOneKept() {
    var heights = MenuBarHeights()
    let builtIn = MenuBarHeights.Screen(displayIdentifier: 1, width: 1512, height: 982, scale: 2)
    _ = heights.height(shown: 25, statusBarThickness: 22, on: builtIn)
    _ = heights.height(shown: 33, statusBarThickness: 22, on: builtIn)

    #expect(heights.height(shown: 0, statusBarThickness: 22, on: builtIn) == 32)
  }

  @Test func theMenuBarIsNeverTakenThinnerThanTheStatusBar() {
    let height = NotchGeometry.menuBarHeight(shown: 22, statusBarThickness: 22)

    #expect(height == 22)
  }
}
