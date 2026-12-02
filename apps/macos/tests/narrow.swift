import AppKit
import SwiftUI
import Testing

@testable import Platform
@testable import Presentation

@MainActor
struct NarrowLiveTests {
  @Test(arguments: zip([CGFloat(800), 1024, 1512], [CGFloat(0), 200, 186]))
  func aSideOfLiveHoldsTheTileAndTheWholeTimeOnEveryScreen(
    screenWidth: CGFloat, notchWidth: CGFloat
  ) {
    let screen = (width: screenWidth, notch: notchWidth)
    let auxiliaryArea = screen.notch > 0 ? (screen.width - screen.notch) / 2 : 0
    let geometry = NotchGeometry(
      screenFrame: CGRect(x: 0, y: 0, width: screen.width, height: 600),
      safeAreaTop: screen.notch > 0 ? 32 : 0,
      leftAreaWidth: auxiliaryArea,
      rightAreaWidth: auxiliaryArea,
      menuBarHeight: 24,
      virtualWidth: ThemeSizes.virtualNotchWidth
    )
    let model = NotchModel(
      isArmed: { _ in false },
      canAnswer: { _ in false },
      canBeChosen: { _ in false },
      send: { _ in },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    model.notchSize = geometry.frame.size
    model.notchSideSpace = geometry.sideSpace
    let tileSide = ThemeSpacing.earTrailing + ThemeSizes.tile + ThemeSpacing.earLeading
    let timeSide =
      ThemeSpacing.earLeading + width(of: "59:59") + ThemeSpacing.earItem + ThemeSizes.badge
      + ThemeSpacing.earTrailing

    #expect(model.liveSideLimit >= tileSide)
    #expect(model.liveSideLimit >= timeSide)
  }

  private func width(of text: String) -> CGFloat {
    let renderer = ImageRenderer(
      content: Text(verbatim: text).font(ThemeTypography.liveMeasure).fixedSize()
    )
    return renderer.nsImage?.size.width ?? .infinity
  }
}
