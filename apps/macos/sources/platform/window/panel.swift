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

  private let onPointerChange: (PointerChange) -> Void
  private var engagement: PointerEngagement
  private var rest: PointerRest
  private var interactiveRegion: CGRect?
  private var canTakeKeys = false
  private var hasOpenedWithoutAClick = false
  private var subject: String?
  private var pointerMonitors: [Any] = []
  private var pendingDwell: Task<Void, Never>?

  public init(
    armingDwell: TimeInterval,
    answerPause: TimeInterval,
    restDelay: TimeInterval,
    leaveDelay: TimeInterval,
    onPointerChange: @escaping (PointerChange) -> Void
  ) {
    self.onPointerChange = onPointerChange
    engagement = PointerEngagement(armingDwell: armingDwell, answerPause: answerPause)
    rest = PointerRest(restDelay: restDelay, leaveDelay: leaveDelay)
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

  public func isArmed(for subject: String) -> Bool {
    engagement.isArmed(for: subject)
  }

  public func canAnswer(_ subject: String) -> Bool {
    engagement.canAnswer(subject, at: ProcessInfo.processInfo.systemUptime)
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
    hasOpenedWithoutAClick: Bool,
    showing subject: String?
  ) {
    interactiveRegion = region
    self.canTakeKeys = canTakeKeys
    self.hasOpenedWithoutAClick = hasOpenedWithoutAClick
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
      matching: Self.pointerMovements.union([.leftMouseDown, .rightMouseDown])
    ) { [weak self] event in
      let isSecondary =
        event.type == .rightMouseDown
        || (event.type == .leftMouseDown && event.modifierFlags.contains(.control))
      if isSecondary {
        self?.secondaryPressed()
      } else if event.type == .leftMouseDown {
        self?.pointerPressed()
      } else {
        self?.pointerMoved()
      }
      let isTakenFromTheView = self?.engagement.isPointerInside == true
      return isSecondary && event.type == .leftMouseDown && isTakenFromTheView ? nil : event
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
        hasOpenedWithoutAClick: hasOpenedWithoutAClick,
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
      onPointerChange(.engaged)
    }
  }

  private func secondaryPressed() {
    follow(reportsEngagement: false) { $0.pointerPressed(on: NSEvent.mouseLocation, at: $1) }
    if engagement.isPointerInside {
      rest.restAtOnce()
      onPointerChange(.secondaryPressed)
    }
  }

  private func follow(
    reportsEngagement: Bool = true,
    _ change: (inout PointerEngagement, TimeInterval) -> Void
  ) {
    let wasEngaged = engagement.isEngaged
    let wasArmed = engagement.isArmed
    let instant = ProcessInfo.processInfo.systemUptime
    change(&engagement, instant)
    if ignoresMouseEvents == engagement.hasPointerMovedInside {
      ignoresMouseEvents = !engagement.hasPointerMovedInside
    }
    if engagement.isArmed, !wasArmed {
      makeKey()
    } else if !engagement.isArmed, isKeyWindow {
      resignKey()
    }
    let wasResting = rest.isResting
    rest.follow(
      isEngaged: engagement.isEngaged,
      isStaying: engagement.isPointerStaying,
      at: instant
    )
    if reportsEngagement, engagement.isEngaged, !wasEngaged {
      onPointerChange(.engaged)
    }
    if rest.isResting != wasResting {
      onPointerChange(rest.isResting ? .rested : .left)
    }
    waitForTheDwell(from: instant)
  }

  private func waitForTheDwell(from instant: TimeInterval) {
    let wakingInstant = [engagement.pendingArmingInstant, rest.pendingInstant]
      .compactMap { $0 }
      .min()
    pendingDwell?.cancel()
    pendingDwell = wakingInstant.map { wakingInstant in
      Task { [weak self] in
        try? await Task.sleep(for: .seconds(wakingInstant - instant))
        guard !Task.isCancelled else { return }
        self?.follow { $0.timePassed(until: $1, pointerAt: NSEvent.mouseLocation) }
      }
    }
  }
}
