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

  @Test func theMenuBarIsWhatTheScreenShowsLessTheLineBelowIt() {
    let height = NotchGeometry.menuBarHeight(shown: 25, ofTheMainMenu: 33, statusBarThickness: 22)

    #expect(height == 24)
  }

  @Test func aMenuBarThatHidesIsAsTallAsTheMainMenuSays() {
    let height = NotchGeometry.menuBarHeight(shown: 0, ofTheMainMenu: 25, statusBarThickness: 22)

    #expect(height == 24)
  }

  @Test func theMenuBarIsNeverThinnerThanTheStatusBar() {
    let height = NotchGeometry.menuBarHeight(shown: 0, ofTheMainMenu: 0, statusBarThickness: 22)

    #expect(height == 22)
  }
}
