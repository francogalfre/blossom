import AppKit
import SwiftUI

public final class SettingsWindow: NSWindow {
  private var previousApplication: NSRunningApplication?

  public init(title: String, size: CGSize) {
    super.init(
      contentRect: CGRect(origin: .zero, size: size),
      styleMask: [.titled, .closable, .fullSizeContentView],
      backing: .buffered,
      defer: true
    )
    self.title = title
    titleVisibility = .hidden
    titlebarAppearsTransparent = true
    isReleasedWhenClosed = false
    acceptsMouseMovedEvents = true
    center()
  }

  public func show(_ content: some View) {
    contentView = NSHostingView(rootView: content)
  }

  public func open() {
    if !isVisible {
      let frontmostApplication = NSWorkspace.shared.frontmostApplication
      let isBlossom =
        frontmostApplication?.processIdentifier == ProcessInfo.processInfo.processIdentifier
      previousApplication = isBlossom ? nil : frontmostApplication
    }
    NSApplication.shared.activate()
    makeKeyAndOrderFront(nil)
  }

  public override func close() {
    super.close()
    guard let previousApplication else { return }
    self.previousApplication = nil
    NSApplication.shared.yieldActivation(to: previousApplication)
    previousApplication.activate()
  }
}
