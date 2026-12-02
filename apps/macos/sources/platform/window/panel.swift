import AppKit
import Carbon.HIToolbox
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
  public var onKeyPressed: (PressedKey) -> Bool = { _ in false }
  public var onEscapePressed: () -> Void = {}
  public var onLeftArrowPressed: () -> Bool = { false }
  public var onPointerOverToastChange: (Bool) -> Void = { _ in }

  private let onPointerChange: (PointerChange) -> Void
  private var engagement: PointerEngagement
  private var rest: PointerRest
  private var hold = KeyboardHold()
  private var pointerOverTheToast = PointerOver()
  private var interactiveRegion: CGRect?
  private var toastRegion: CGRect?
  private var canTakeKeys = false
  private var takesTheKeyboard = false
  private var hasOpenedWithoutAClick = false
  private var keepsTheKeysWhereItWas = false
  private var subject: String?
  private var pointerMonitors: [Any] = []
  private var pendingDwell: Task<Void, Never>?
  private var keyboardLoan = KeyboardLoan()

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
    acceptsMouseMovedEvents = true
    level = Self.aboveMenuBarExtras
    collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary, .ignoresCycle]
  }

  public override var canBecomeKey: Bool { hasTheKeyboard }

  public override var canBecomeMain: Bool { false }

  public func isArmed(for subject: String) -> Bool {
    engagement.isArmed(for: subject) || isHeld(for: subject)
  }

  public func canBeChosen(_ subject: String) -> Bool {
    engagement.hasPaused(for: subject, at: ProcessInfo.processInfo.systemUptime)
  }

  public func canAnswer(_ subject: String) -> Bool {
    let instant = ProcessInfo.processInfo.systemUptime
    return engagement.canAnswer(subject, at: instant)
      || (isHeld(for: subject) && engagement.hasPaused(for: subject, at: instant))
  }

  public override func becomeKey() {
    super.becomeKey()
    if !hasTheKeyboard {
      resignKey()
    }
  }

  public override func resignKey() {
    super.resignKey()
    if hasTheKeyboard {
      _ = keyboardLoan.giveBack()
    }
    if engagement.isArmed {
      engagement.keyboardLost()
    }
    if hold.isHeld {
      hold.keyboardLost()
      onKeyboardLost()
    }
  }

  public override func sendEvent(_ event: NSEvent) {
    if event.type == .keyDown, takes(event) {
      return
    }
    super.sendEvent(event)
  }

  public override func noResponder(for eventSelector: Selector) {
    guard !Self.isQuiet(eventSelector) else { return }
    super.noResponder(for: eventSelector)
  }

  static func isQuiet(_ eventSelector: Selector) -> Bool {
    eventSelector == #selector(NSResponder.keyDown(with:))
  }

  func takes(_ keyDown: NSEvent) -> Bool {
    guard hasTheKeyboard, !keyDown.isARepeat else { return true }
    switch Int(keyDown.keyCode) {
    case kVK_Escape where isComposingText:
      return false
    case kVK_Escape:
      onEscapePressed()
      return true
    case kVK_LeftArrow:
      return onLeftArrowPressed()
    default:
      guard hold.isHeld || !engagement.isKeepingTheKeysWhereThePanelWas else { return true }
      return onKeyPressed(PressedKey.of(keyDown))
    }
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
    followTheToast { $0.regionChanged(to: screenRegion(of: toastRegion), pointerAt: $1) }
  }

  public func interact(
    within region: CGRect?,
    canTakeKeys: Bool,
    takesTheKeyboard: Bool,
    hasOpenedWithoutAClick: Bool,
    keepsTheKeysWhereItWas: Bool,
    showing subject: String?
  ) {
    interactiveRegion = region
    self.canTakeKeys = canTakeKeys
    self.takesTheKeyboard = takesTheKeyboard
    self.hasOpenedWithoutAClick = hasOpenedWithoutAClick
    self.keepsTheKeysWhereItWas = keepsTheKeysWhereItWas
    self.subject = subject
    followTheRegions()
    regionChanged()
  }

  public func watchThePointer(overTheToastIn region: CGRect?) {
    toastRegion = region
    followTheRegions()
    followTheToast { $0.regionChanged(to: screenRegion(of: region), pointerAt: $1) }
  }

  private func isHeld(for subject: String) -> Bool {
    hold.isHeld(for: subject) && engagement.isShowing(subject)
  }

  private var hasTheKeyboard: Bool {
    engagement.isArmed || hold.isHeld
  }

  private var isComposingText: Bool {
    (firstResponder as? NSTextView)?.hasMarkedText() == true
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
      let isTakenFromTheView = self?.engagement.isPointerInside == true
      return isSecondary && event.type == .leftMouseDown && isTakenFromTheView ? nil : event
    }
    pointerMonitors = [global, local].compactMap { $0 }
  }

  private func stopWatchingThePointer() {
    pointerMonitors.forEach(NSEvent.removeMonitor)
    pointerMonitors = []
  }

  private func followTheRegions() {
    if interactiveRegion == nil, toastRegion == nil {
      stopWatchingThePointer()
    } else {
      watchThePointer()
    }
  }

  private func screenRegion(of region: CGRect?) -> CGRect? {
    region.map { region in
      CGRect(
        x: frame.minX + region.minX,
        y: frame.maxY - region.maxY,
        width: region.width,
        height: region.height
      )
    }
  }

  private func followTheToast(_ change: (inout PointerOver, CGPoint) -> Void) {
    let wasOver = pointerOverTheToast.isOver
    change(&pointerOverTheToast, NSEvent.mouseLocation)
    if pointerOverTheToast.isOver != wasOver {
      onPointerOverToastChange(pointerOverTheToast.isOver)
    }
  }

  private func regionChanged() {
    let region = screenRegion(of: interactiveRegion)
    follow { engagement, instant in
      hold.regionChanged(
        canTakeKeys: canTakeKeys,
        takesTheKeyboard: takesTheKeyboard,
        hasOpenedWithoutAClick: hasOpenedWithoutAClick
      )
      hold.subjectShown(subject)
      engagement.regionChanged(
        to: region,
        canTakeKeys: canTakeKeys,
        hasOpenedWithoutAClick: hasOpenedWithoutAClick,
        keepsTheKeysWhereItWas: keepsTheKeysWhereItWas,
        showing: subject,
        pointerAt: NSEvent.mouseLocation,
        at: instant
      )
    }
  }

  private func pointerMoved() {
    follow { $0.pointerMoved(to: NSEvent.mouseLocation, at: $1) }
    followTheToast { $0.pointerMoved(to: $1) }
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
    let hadTheKeyboard = hasTheKeyboard
    let instant = ProcessInfo.processInfo.systemUptime
    change(&engagement, instant)
    if ignoresMouseEvents == engagement.hasPointerMovedInside {
      ignoresMouseEvents = !engagement.hasPointerMovedInside
    }
    if hasTheKeyboard, !hadTheKeyboard {
      keyboardLoan.take(
        from: NSApplication.shared.keyWindow,
        isApplicationActive: NSApplication.shared.isActive,
        for: self
      )
      makeKey()
    } else if !hasTheKeyboard, isKeyWindow {
      giveTheKeyboardBack()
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
