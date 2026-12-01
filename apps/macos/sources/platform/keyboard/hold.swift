struct KeyboardHold {
  private(set) var isHeld = false
  private var isAskedFor = false
  private var chosenSubject: String?

  func isHeld(for subject: String) -> Bool {
    isHeld && subject == chosenSubject
  }

  mutating func regionChanged(
    canTakeKeys: Bool,
    takesTheKeyboard: Bool,
    hasOpenedWithoutAClick: Bool
  ) {
    let isNewlyAskedFor = takesTheKeyboard && !isAskedFor
    isAskedFor = takesTheKeyboard
    isHeld = isNewlyAskedFor || (isHeld && canTakeKeys && !hasOpenedWithoutAClick)
    if isNewlyAskedFor || !isHeld {
      chosenSubject = nil
    }
  }

  mutating func subjectShown(_ subject: String?) {
    if isHeld, chosenSubject == nil {
      chosenSubject = subject
    }
  }

  mutating func keyboardLost() {
    isHeld = false
    chosenSubject = nil
  }
}
