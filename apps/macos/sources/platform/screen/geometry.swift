import AppKit

public struct NotchGeometry: Equatable, Sendable {
  public let frame: CGRect
  public let sideSpace: CGFloat

  public init(
    screenFrame: CGRect,
    safeAreaTop: CGFloat,
    leftAreaWidth: CGFloat,
    rightAreaWidth: CGFloat,
    virtualSize: CGSize
  ) {
    let hasHardwareNotch = safeAreaTop > 0 && leftAreaWidth > 0 && rightAreaWidth > 0
    let size =
      hasHardwareNotch
      ? CGSize(width: screenFrame.width - leftAreaWidth - rightAreaWidth, height: safeAreaTop)
      : virtualSize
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
  public init(virtualSize: CGSize, isOnMainDisplay: Bool) {
    let mainDisplay = NSScreen.screens.first
    let screen =
      isOnMainDisplay
      ? mainDisplay
      : NSScreen.screens.first { $0.safeAreaInsets.top > 0 } ?? mainDisplay
    self.init(
      screenFrame: screen?.frame ?? .zero,
      safeAreaTop: screen?.safeAreaInsets.top ?? 0,
      leftAreaWidth: screen?.auxiliaryTopLeftArea?.width ?? 0,
      rightAreaWidth: screen?.auxiliaryTopRightArea?.width ?? 0,
      virtualSize: virtualSize
    )
  }
}
