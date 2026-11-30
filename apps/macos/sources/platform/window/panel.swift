import AppKit
import SwiftUI

public final class NotchPanel: NSPanel {
  private static let aboveMenuBarExtras = NSWindow.Level(
    rawValue: NSWindow.Level.statusBar.rawValue + 1
  )

  public init(content: some View) {
    super.init(
      contentRect: .zero,
      styleMask: [.borderless, .nonactivatingPanel],
      backing: .buffered,
      defer: false
    )
    isOpaque = false
    backgroundColor = .clear
    hasShadow = false
    isMovable = false
    hidesOnDeactivate = false
    ignoresMouseEvents = true
    level = Self.aboveMenuBarExtras
    collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
    contentView = NSHostingView(rootView: content)
  }

  public override var canBecomeKey: Bool { false }

  public override var canBecomeMain: Bool { false }

  public func place(over notchFrame: CGRect, trailingAllowance: CGFloat) {
    var frame = notchFrame
    frame.size.width += trailingAllowance
    setFrame(frame, display: true)
    orderFrontRegardless()
  }
}
