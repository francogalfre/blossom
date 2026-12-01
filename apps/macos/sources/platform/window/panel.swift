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
  private var engagement: PointerEngagement
  private var interactiveRegion: CGRect?
  private var canTakeKeys = false
  private var hasOpenedByItself = false
  private var subject: String?
  private var pointerMonitors: [Any] = []
  private var pendingDwell: Task<Void, Never>?
  private var keyboardLoan = KeyboardLoan()

  public init(
    armingDwell: TimeInterval,
    answerPause: TimeInterval,
    onEngage: @escaping () -> Void
  ) {
    self.onEngage = onEngage
    engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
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
    acceptsMouseMovedEvents = true
    level = Self.aboveMenuBarExtras
    collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
  }

  public override var canBecomeKey: Bool { engagement.isArmed }

  public override var canBecomeMain: Bool { false }

  public var canAnswer: Bool {
    engagement.canAnswer(at: ProcessInfo.processInfo.systemUptime)
  }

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
      _ = keyboardLoan.giveBack()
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

  public func interact(
    within region: CGRect?,
    canTakeKeys: Bool,
    hasOpenedByItself: Bool,
    showing subject: String?
  ) {
    interactiveRegion = region
    self.canTakeKeys = canTakeKeys
    self.hasOpenedByItself = hasOpenedByItself
    self.subject = subject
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
    follow { engagement, instant in
      engagement.regionChanged(
        to: region,
        canTakeKeys: canTakeKeys,
        hasOpenedByItself: hasOpenedByItself,
        showing: subject,
        pointerAt: NSEvent.mouseLocation,
        at: instant
      )
    }
  }

  private func pointerMoved() {
    follow { $0.pointerMoved(to: NSEvent.mouseLocation, at: $1) }
  }

  private func pointerPressed() {
    let wasEngaged = engagement.isEngaged
    follow { $0.pointerPressed(on: NSEvent.mouseLocation, at: $1) }
    if wasEngaged, engagement.isEngaged {
      onEngage()
    }
  }

  private func follow(_ change: (inout PointerEngagement, TimeInterval) -> Void) {
    let wasEngaged = engagement.isEngaged
    let wasArmed = engagement.isArmed
    let instant = ProcessInfo.processInfo.systemUptime
    change(&engagement, instant)
    if ignoresMouseEvents == engagement.hasPointerMovedInside {
      ignoresMouseEvents = !engagement.hasPointerMovedInside
    }
    if engagement.isArmed, !wasArmed {
      keyboardLoan.take(
        from: NSApplication.shared.keyWindow,
        isApplicationActive: NSApplication.shared.isActive,
        for: self
      )
      makeKey()
    } else if !engagement.isArmed, isKeyWindow {
      giveTheKeyboardBack()
    }
    if engagement.isEngaged, !wasEngaged {
      onEngage()
    }
    waitForTheDwell(from: instant)
  }

  private func giveTheKeyboardBack() {
    let lender = keyboardLoan.giveBack()
    if let lender, lender.isVisible, lender.isOnActiveSpace, NSApplication.shared.isActive {
      lender.makeKey()
    }
    if isKeyWindow {
      resignKey()
    }
  }

  private func waitForTheDwell(from instant: TimeInterval) {
    pendingDwell?.cancel()
    pendingDwell = engagement.pendingArmingInstant.map { armingInstant in
      Task { [weak self] in
        try? await Task.sleep(for: .seconds(armingInstant - instant))
        guard !Task.isCancelled else { return }
        self?.follow { $0.timePassed(until: $1, pointerAt: NSEvent.mouseLocation) }
      }
    }
  }
}
