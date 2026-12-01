import CoreGraphics
import Testing

@testable import Presentation

@MainActor
struct StageBarTests {
  @Test func aStageIsThirtyWideWithThreeBetweenTwo() {
    #expect(StageBarView.naturalWidth(count: 4) == 129)
    #expect(StageBarView.naturalWidth(count: 1) == 30)
    #expect(StageBarView.naturalWidth(count: 0) == 0)
  }

  @Test func aBarWithRoomDrawsItsStagesWhole() {
    #expect(StageBarView.scale(count: 4, width: 300) == 1)
    #expect(StageBarView.scale(count: 4, width: 129) == 1)
  }

  @Test func aBarWithoutRoomShrinksItsStagesAndTheirGapsAlike() {
    #expect(StageBarView.scale(count: 4, width: 64.5) == 0.5)
    #expect(StageBarView.scale(count: 4, width: -1) == 0)
  }
}
