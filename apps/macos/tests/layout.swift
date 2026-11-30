import CoreGraphics
import Testing

@testable import Presentation

struct RequestAnswersLayoutTests {
  private let layout = RequestAnswersLayout(arrangements: [[[0, 1, 2]], [[0, 1], [2]]])
  private let available: CGFloat = 356

  @Test func optionsThatFitOneRowShareIt() {
    #expect(layout.rows(fitting: available, idealWidths: [100, 120, 80]) == [[0, 1, 2]])
  }

  @Test func optionsThatFillOneRowExactlyShareIt() {
    #expect(layout.rows(fitting: available, idealWidths: [100, 124, 120]) == [[0, 1, 2]])
  }

  @Test func optionsThatDoNotFitOneRowTakeTheNextArrangement() {
    #expect(layout.rows(fitting: available, idealWidths: [100, 125, 120]) == [[0, 1], [2]])
  }

  @Test func optionsThatFitNoArrangementTakeTheLast() {
    #expect(layout.rows(fitting: available, idealWidths: [200, 200, 120]) == [[0, 1], [2]])
  }

  @Test func optionsMeasuredWithoutAWidthTakeTheFirstArrangement() {
    #expect(layout.rows(fitting: nil, idealWidths: [200, 200, 120]) == [[0, 1, 2]])
  }
}
