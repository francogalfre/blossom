import CoreGraphics
import Testing

@testable import Platform

struct PointerOverTests {
  private let toast = CGRect(x: 100, y: 800, width: 360, height: 90)
  private let inside = CGPoint(x: 200, y: 850)
  private let outside = CGPoint(x: 600, y: 850)

  @Test func aToastThatAppearsUnderAParkedPointerIsNotHeld() {
    var over = PointerOver()

    over.regionChanged(to: toast, pointerAt: inside)

    #expect(!over.isOver)
  }

  @Test func thePointerThatMovesOntoTheToastIsOverItUntilItLeaves() {
    var over = PointerOver()
    over.regionChanged(to: toast, pointerAt: outside)

    over.pointerMoved(to: inside)
    #expect(over.isOver)

    over.pointerMoved(to: outside)
    #expect(!over.isOver)
  }

  @Test func aToastThatLeavesIsNoLongerUnderThePointer() {
    var over = PointerOver()
    over.regionChanged(to: toast, pointerAt: outside)
    over.pointerMoved(to: inside)

    over.regionChanged(to: toast, pointerAt: inside)
    #expect(over.isOver)

    over.regionChanged(to: nil, pointerAt: inside)
    #expect(!over.isOver)

    over.pointerMoved(to: inside)
    #expect(!over.isOver)
  }
}
