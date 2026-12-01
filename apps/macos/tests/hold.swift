import Testing

@testable import Platform

struct KeyboardHoldTests {
  @Test func theBarTakesTheKeyboardWithoutThePointer() {
    var hold = KeyboardHold()

    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    #expect(hold.isHeld)
  }

  @Test func aPanelReachedFromTheBarKeepsTheKeyboardUntilItCloses() {
    var hold = KeyboardHold()
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: false)

    #expect(hold.isHeld)

    hold.regionChanged(canTakeKeys: false, takesTheKeyboard: false, hasOpenedWithoutAClick: false)

    #expect(!hold.isHeld)

    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: false)

    #expect(!hold.isHeld)
  }

  @Test func theHoldKeepsTheKeysOnlyForTheFirstSubjectTheBarOpens() {
    var hold = KeyboardHold()
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)
    hold.subjectShown(nil)

    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: false)
    hold.subjectShown("first")

    #expect(hold.isHeld(for: "first"))

    hold.subjectShown("second")

    #expect(hold.isHeld)
    #expect(!hold.isHeld(for: "second"))
  }

  @Test func aPanelThatOpensByItselfEndsTheHold() {
    var hold = KeyboardHold()
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: false, hasOpenedWithoutAClick: true)

    #expect(!hold.isHeld)
  }

  @Test func aKeyboardLostWhileTheBarIsOpenIsNotTakenBack() {
    var hold = KeyboardHold()
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    hold.keyboardLost()
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    #expect(!hold.isHeld)

    hold.regionChanged(canTakeKeys: false, takesTheKeyboard: false, hasOpenedWithoutAClick: false)
    hold.regionChanged(canTakeKeys: true, takesTheKeyboard: true, hasOpenedWithoutAClick: false)

    #expect(hold.isHeld)
  }
}
