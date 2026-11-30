import AppKit
import SwiftUI

public final class NotchPanel: NSPanel {
  private static let aboveMenuBarExtras = NSWindow.Level(
    rawValue: NSWindow.Level.statusBar.rawValue + 1
  )
  private static let pointerMovements: NSEvent.EventTypeMask = [
    .mouseMoved,
    .leftMouseDragged, .rightMouseDragged, .otherMouseDragged,
    .leftMouseUp, .rightMouseUp, .otherMouseUp,
  ]

  private let onEngage: () -> Void
  private var engagement = PointerEngagement()
  private var interactiveRegion: CGRect?
  private var canTakeKeys = false
  private var pointerMonitors: [Any] = []

  public init(onEngage: @escaping () -> Void) {
    self.onEngage = onEngage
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
  }

  public override var canBecomeKey: Bool { engagement.isArmed }

  public override var canBecomeMain: Bool { false }

  public override func becomeKey() {
    super.becomeKey()
    if !engagement.isArmed {
      resignKey()
    }
  }

  public override func resignKey() {
    super.resignKey()
    if engagement.isArmed {
      engagement.keyboardLost()
    }
  }

  public override func sendEvent(_ event: NSEvent) {
    if event.type == .keyDown, !engagement.isArmed || event.isARepeat {
      return
    }
    super.sendEvent(event)
  }

  public func show(_ content: some View) {
    contentView = NSHostingView(rootView: content)
  }

  public func place(over notchFrame: CGRect, canvas: CGSize) {
    let frame = CGRect(
      x: notchFrame.midX - canvas.width / 2,
      y: notchFrame.maxY - canvas.height,
      width: canvas.width,
      height: canvas.height
    )
    setFrame(frame, display: true)
    orderFrontRegardless()
    regionChanged()
  }

  public func interact(within region: CGRect?, canTakeKeys: Bool) {
    interactiveRegion = region
    self.canTakeKeys = canTakeKeys
    if region == nil {
      stopWatchingThePointer()
    } else {
      watchThePointer()
    }
    regionChanged()
  }

  private func watchThePointer() {
    guard pointerMonitors.isEmpty else { return }
    let global = NSEvent.addGlobalMonitorForEvents(matching: Self.pointerMovements) {
      [weak self] _ in
      self?.pointerMoved()
    }
    let local = NSEvent.addLocalMonitorForEvents(
      matching: Self.pointerMovements.union(.leftMouseDown)
    ) { [weak self] event in
      if event.type == .leftMouseDown {
        self?.pointerPressed()
      } else {
        self?.pointerMoved()
      }
      return event
    }
    pointerMonitors = [global, local].compactMap { $0 }
  }

  private func stopWatchingThePointer() {
    pointerMonitors.forEach(NSEvent.removeMonitor)
    pointerMonitors = []
  }

  private func regionChanged() {
    let region = interactiveRegion.map { region in
      CGRect(
        x: frame.minX + region.minX,
        y: frame.maxY - region.maxY,
        width: region.width,
        height: region.height
      )
    }
    follow { engagement in
      engagement.regionChanged(
        to: region,
        canTakeKeys: canTakeKeys,
        pointerAt: NSEvent.mouseLocation
      )
    }
  }

  private func pointerMoved() {
    follow { $0.pointerMoved(to: NSEvent.mouseLocation) }
  }

  private func pointerPressed() {
    follow { $0.pointerPressed(at: NSEvent.mouseLocation) }
  }

  private func follow(_ change: (inout PointerEngagement) -> Void) {
    let wasEngaged = engagement.isEngaged
    let wasArmed = engagement.isArmed
    change(&engagement)
    if ignoresMouseEvents == engagement.hasPointerMovedInside {
      ignoresMouseEvents = !engagement.hasPointerMovedInside
    }
    if engagement.isArmed, !wasArmed {
      makeKey()
    } else if !engagement.isArmed, isKeyWindow {
      resignKey()
    }
    if engagement.isEngaged, !wasEngaged {
      onEngage()
    }
  }
}
