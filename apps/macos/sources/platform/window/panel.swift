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
  private static let pointerPresses: NSEvent.EventTypeMask = [
    .leftMouseDown, .rightMouseDown, .otherMouseDown,
  ]

  public var onKeyboardLost: () -> Void = {}

  private let onPointerChange: (PointerChange) -> Void
  private var engagement: PointerEngagement
  private var rest: PointerRest
  private var hold = KeyboardHold()
  private var interactiveRegion: CGRect?
  private var canTakeKeys = false
  private var takesTheKeyboard = false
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

  public override var canBecomeKey: Bool { hasTheKeyboard }

  public override var canBecomeMain: Bool { false }

  public var canAnswer: Bool {
    engagement.canAnswer(at: ProcessInfo.processInfo.systemUptime)
  }

  public override func becomeKey() {
    super.becomeKey()
    if !hasTheKeyboard {
      resignKey()
    }
  }

  public override func resignKey() {
    super.resignKey()
    if engagement.isArmed {
      engagement.keyboardLost()
    }
    if hold.isHeld {
      hold.keyboardLost()
      onKeyboardLost()
    }
  }

  public override func sendEvent(_ event: NSEvent) {
    if event.type == .keyDown, !hasTheKeyboard || event.isARepeat {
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
    takesTheKeyboard: Bool,
    hasOpenedWithoutAClick: Bool,
    showing subject: String?
  ) {
    interactiveRegion = region
    self.canTakeKeys = canTakeKeys
    self.takesTheKeyboard = takesTheKeyboard
    self.hasOpenedWithoutAClick = hasOpenedWithoutAClick
    self.subject = subject
    if region == nil {
      stopWatchingThePointer()
    } else {
      watchThePointer()
    }
    regionChanged()
  }

  private var hasTheKeyboard: Bool {
    engagement.isArmed || hold.isHeld
  }

  private func watchThePointer() {
    guard pointerMonitors.isEmpty else { return }
    let global = NSEvent.addGlobalMonitorForEvents(
      matching: Self.pointerMovements.union(Self.pointerPresses)
    ) { [weak self] event in
      if Self.pointerPresses.contains(NSEvent.EventTypeMask(type: event.type)) {
        self?.pointerPressedElsewhere()
      } else {
        self?.pointerMoved()
      }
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
      hold.regionChanged(
        canTakeKeys: canTakeKeys,
        takesTheKeyboard: takesTheKeyboard,
        hasOpenedWithoutAClick: hasOpenedWithoutAClick
      )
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

  private func pointerPressedElsewhere() {
    if hold.isHeld {
      hold.keyboardLost()
      onKeyboardLost()
    }
    pointerMoved()
  }

  private func pointerPressed() {
    let wasEngaged = engagement.isEngaged
    follow(isPress: true) { $0.pointerPressed(on: NSEvent.mouseLocation, at: $1) }
    if wasEngaged, engagement.isEngaged {
      onPointerChange(.engaged)
    }
  }

  private func secondaryPressed() {
    follow(isPress: true, reportsEngagement: false) {
      $0.pointerPressed(on: NSEvent.mouseLocation, at: $1)
    }
    if engagement.isPointerInside {
      onPointerChange(.secondaryPressed)
    }
  }

  private func follow(
    isPress: Bool = false,
    reportsEngagement: Bool = true,
    _ change: (inout PointerEngagement, TimeInterval) -> Void
  ) {
    let wasEngaged = engagement.isEngaged
    let hadTheKeyboard = hasTheKeyboard
    let instant = ProcessInfo.processInfo.systemUptime
    change(&engagement, instant)
    if ignoresMouseEvents == engagement.hasPointerMovedInside {
      ignoresMouseEvents = !engagement.hasPointerMovedInside
    }
    if hasTheKeyboard, !hadTheKeyboard {
      makeKey()
    } else if !hasTheKeyboard, isKeyWindow {
      resignKey()
    }
    let wasResting = rest.isResting
    rest.follow(
      isEngaged: engagement.isEngaged,
      isInside: engagement.isPointerInside,
      isPressed: isPress,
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
