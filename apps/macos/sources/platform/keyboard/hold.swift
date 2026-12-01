struct KeyboardHold {
  private(set) var isHeld = false
  private var isAskedFor = false

  mutating func regionChanged(
    canTakeKeys: Bool,
    takesTheKeyboard: Bool,
    hasOpenedWithoutAClick: Bool
  ) {
    let isNewlyAskedFor = takesTheKeyboard && !isAskedFor
    isAskedFor = takesTheKeyboard
    isHeld = isNewlyAskedFor || (isHeld && canTakeKeys && !hasOpenedWithoutAClick)
  }

  mutating func keyboardLost() {
    isHeld = false
  }
}
