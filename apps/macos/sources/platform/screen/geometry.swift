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
  public init(
    virtualWidth: CGFloat,
    isOnMainDisplay: Bool,
    menuBarHeights: inout MenuBarHeights
  ) {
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
      menuBarHeight: menuBarHeights.height(
        shown: screenFrame.maxY - (screen?.visibleFrame.maxY ?? screenFrame.maxY),
        statusBarThickness: NSStatusBar.system.thickness,
        on: MenuBarHeights.Screen(
          displayIdentifier: Self.displayIdentifier(of: screen),
          width: screenFrame.width,
          height: screenFrame.height,
          scale: screen?.backingScaleFactor ?? 1
        )
      ),
      virtualWidth: virtualWidth
    )
  }

  static func menuBarHeight(shown: CGFloat, statusBarThickness: CGFloat) -> CGFloat {
    max(shown - excessOfTheShownHeight, statusBarThickness)
  }

  private static let excessOfTheShownHeight: CGFloat = 1
  private static let screenNumberKey = NSDeviceDescriptionKey("NSScreenNumber")

  @MainActor
  private static func displayIdentifier(of screen: NSScreen?) -> UInt32 {
    (screen?.deviceDescription[screenNumberKey] as? NSNumber)?.uint32Value ?? 0
  }
}
