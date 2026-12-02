import AppKit
import Carbon.HIToolbox
import Testing

@testable import Platform

@MainActor
struct QuietKeyTests {
  struct PanelKeys: CustomTestStringConvertible, Sendable {
    let panel: String
    let withoutEffect: [Int]
    let withEffect: [Int]

    var testDescription: String { panel }
  }

  nonisolated private static let panels = [
    PanelKeys(
      panel: "peek",
      withoutEffect: [kVK_ANSI_X, kVK_RightArrow, kVK_Tab, kVK_Delete, kVK_Space],
      withEffect: [kVK_DownArrow, kVK_UpArrow, kVK_Return]
    ),
    PanelKeys(
      panel: "detail",
      withoutEffect: [kVK_ANSI_X, kVK_DownArrow, kVK_RightArrow, kVK_Tab],
      withEffect: [kVK_Delete, kVK_Return]
    ),
    PanelKeys(
      panel: "request",
      withoutEffect: [kVK_ANSI_X, kVK_Return, kVK_RightArrow],
      withEffect: [kVK_Tab]
    ),
    PanelKeys(
      panel: "context menu",
      withoutEffect: [kVK_ANSI_X, kVK_RightArrow, kVK_Tab],
      withEffect: [kVK_DownArrow, kVK_UpArrow, kVK_Return]
    ),
    PanelKeys(
      panel: "plugin panel",
      withoutEffect: [kVK_ANSI_X, kVK_RightArrow],
      withEffect: [kVK_DownArrow, kVK_UpArrow, kVK_Return]
    ),
    PanelKeys(
      panel: "introduction",
      withoutEffect: [kVK_DownArrow, kVK_Tab],
      withEffect: [kVK_Return, kVK_ANSI_O]
    ),
  ]
  private let region = CGRect(x: -5000, y: -5000, width: 10, height: 10)

  @Test(arguments: panels)
  func everyKeyTheCoreLeavesGoesOnToTheViewsAndEndsQuietlyWhereNoneTakesIt(keys: PanelKeys) {
    var pressed: [String] = []
    let panel = heldPanel()
    panel.onKeyPressed = { key in
      pressed.append(key.typed)
      return false
    }

    for keyCode in keys.withoutEffect + keys.withEffect {
      #expect(!panel.takes(press(keyCode)))
    }

    #expect(pressed.count == keys.withoutEffect.count + keys.withEffect.count)
    #expect(NotchPanel.isQuiet(#selector(NSResponder.keyDown(with:))))
  }

  @Test func onlyAKeyThatNothingTookIsQuieted() {
    for selector in [
      #selector(NSResponder.mouseDown(with:)),
      #selector(NSResponder.scrollWheel(with:)),
      #selector(NSResponder.keyUp(with:)),
      #selector(NSResponder.flagsChanged(with:)),
    ] {
      #expect(!NotchPanel.isQuiet(selector))
    }
  }

  @Test func aKeyThatTheViewOfThePanelDeclaresStillReachesIt() {
    let panel = heldPanel()
    let view = KeyRecordingView()
    panel.contentView = view
    panel.makeFirstResponder(view)

    panel.sendEvent(press(kVK_DownArrow))
    panel.sendEvent(press(kVK_ANSI_X))

    #expect(view.keyCodes == [UInt16(kVK_DownArrow), UInt16(kVK_ANSI_X)])
  }

  private func heldPanel() -> NotchPanel {
    let panel = NotchPanel(
      armingDwell: 0, answerPause: 0, restDelay: 0, leaveDelay: 0, swipeAxisLock: 4,
      swipeDominance: 1.5, swipeDistance: 16
    ) { _ in }
    panel.interact(
      within: region,
      canTakeKeys: true,
      takesTheKeyboard: true,
      hasOpenedWithoutAClick: false,
      keepsTheKeysWhereItWas: false,
      showing: nil
    )
    return panel
  }

  private func press(_ keyCode: Int) -> NSEvent {
    NSEvent.keyEvent(
      with: .keyDown,
      location: .zero,
      modifierFlags: [],
      timestamp: 0,
      windowNumber: 0,
      context: nil,
      characters: "",
      charactersIgnoringModifiers: "",
      isARepeat: false,
      keyCode: UInt16(keyCode)
    )!
  }
}

private final class KeyRecordingView: NSView {
  private(set) var keyCodes: [UInt16] = []

  override var acceptsFirstResponder: Bool { true }

  override func keyDown(with event: NSEvent) {
    keyCodes.append(event.keyCode)
  }
}
