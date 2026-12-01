import CoreGraphics
import Testing

@testable import Platform

struct NotchGeometryTests {
  private let screenFrame = CGRect(x: 0, y: 0, width: 1512, height: 982)
  private let virtualSize = CGSize(width: 190, height: 32)

  @Test func measuresTheHardwareNotchBetweenTheAuxiliaryAreas() {
    let geometry = NotchGeometry(
      screenFrame: screenFrame,
      safeAreaTop: 38,
      leftAreaWidth: 663,
      rightAreaWidth: 663,
      virtualSize: virtualSize
    )

    #expect(geometry.frame == CGRect(x: 663, y: 944, width: 186, height: 38))
    #expect(geometry.sideSpace == 663)
  }

  @Test func centersAVirtualNotchOnScreensWithoutOne() {
    let geometry = NotchGeometry(
      screenFrame: screenFrame,
      safeAreaTop: 0,
      leftAreaWidth: 0,
      rightAreaWidth: 0,
      virtualSize: virtualSize
    )

    #expect(geometry.frame == CGRect(x: 661, y: 950, width: 190, height: 32))
    #expect(geometry.sideSpace == 661)
  }
}
