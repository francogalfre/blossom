import AppKit

public struct NotchGeometry: Equatable, Sendable {
  public let frame: CGRect
  public let sideSpace: CGFloat

  public init(
    screenFrame: CGRect,
    safeAreaTop: CGFloat,
    leftAreaWidth: CGFloat,
    rightAreaWidth: CGFloat,
    menuBarHeight: CGFloat,
    virtualWidth: CGFloat
  ) {
    let hasHardwareNotch = safeAreaTop > 0 && leftAreaWidth > 0 && rightAreaWidth > 0
    let size =
      hasHardwareNotch
      ? CGSize(width: screenFrame.width - leftAreaWidth - rightAreaWidth, height: safeAreaTop)
      : CGSize(width: virtualWidth, height: menuBarHeight)
    let originX =
      hasHardwareNotch
      ? screenFrame.minX + leftAreaWidth
      : screenFrame.midX - size.width / 2

    sideSpace =
      hasHardwareNotch
      ? min(leftAreaWidth, rightAreaWidth)
      : (screenFrame.width - size.width) / 2
    frame = CGRect(
      x: originX,
      y: screenFrame.maxY - size.height,
      width: size.width,
      height: size.height
    )
  }

  @MainActor
  public init(virtualWidth: CGFloat, isOnMainDisplay: Bool) {
    let mainDisplay = NSScreen.screens.first
    let screen =
      isOnMainDisplay
      ? mainDisplay
      : NSScreen.screens.first { $0.safeAreaInsets.top > 0 } ?? mainDisplay
    let screenFrame = screen?.frame ?? .zero
    self.init(
      screenFrame: screenFrame,
      safeAreaTop: screen?.safeAreaInsets.top ?? 0,
      leftAreaWidth: screen?.auxiliaryTopLeftArea?.width ?? 0,
      rightAreaWidth: screen?.auxiliaryTopRightArea?.width ?? 0,
      menuBarHeight: Self.menuBarHeight(
        shown: screenFrame.maxY - (screen?.visibleFrame.maxY ?? screenFrame.maxY),
        ofTheMainMenu: NSApplication.shared.mainMenu?.menuBarHeight ?? 0,
        statusBarThickness: NSStatusBar.system.thickness
      ),
      virtualWidth: virtualWidth
    )
  }

  static func menuBarHeight(
    shown: CGFloat,
    ofTheMainMenu reported: CGFloat,
    statusBarThickness: CGFloat
  ) -> CGFloat {
    let measured = shown > 0 ? shown : reported
    return max(measured - lineBelowTheMenuBar, statusBarThickness)
  }

  private static let lineBelowTheMenuBar: CGFloat = 1
}
