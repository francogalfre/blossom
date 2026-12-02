import CoreGraphics
import Testing

@testable import Presentation

struct EarSwellTests {
  private let notch = CGRect(x: 267.5, y: 0, width: 185, height: 32)
  private let growth = ThemeSizes.pointedEarGrowth

  @Test func thePointedEarGrowsOnItsOwnSideAndBelow() {
    let ear = CGRect(x: notch.minX, y: 0, width: 245, height: notch.height)

    let swollen = EarSwell.bounds(ear, notch: notch, form: .ear, freeSide: 221)

    #expect(swollen.minX == ear.minX)
    #expect(swollen.maxX == ear.maxX + growth.width)
    #expect(swollen.minY == ear.minY)
    #expect(swollen.maxY == ear.maxY + growth.height)
  }

  @Test func pointedLiveGrowsOnBothSides() {
    let live = CGRect(x: notch.minX - 120, y: 0, width: notch.width + 240, height: notch.height)

    let swollen = EarSwell.bounds(live, notch: notch, form: .live, freeSide: 221)

    #expect(swollen.minX == live.minX - growth.width)
    #expect(swollen.maxX == live.maxX + growth.width)
    #expect(swollen.maxY == live.maxY + growth.height)
  }

  @Test func aSideNeverGrowsPastTheFreeSpaceBesideTheNotch() {
    let live = CGRect(x: notch.minX - 216, y: 0, width: notch.width + 432, height: notch.height)

    let swollen = EarSwell.bounds(live, notch: notch, form: .live, freeSide: 221)

    #expect(notch.minX - swollen.minX == 221)
    #expect(swollen.maxX - notch.maxX == 221)
  }

  @Test(arguments: [ShellForm.menu, .toast, .panel, .command])
  func onlyTheEarAndLiveSwell(form: ShellForm) {
    let panel = CGRect(x: 170, y: 0, width: 380, height: 228)

    #expect(EarSwell.bounds(panel, notch: notch, form: form, freeSide: 221) == panel)
  }
}
