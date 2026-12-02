import Bridge
import Testing

@testable import Presentation

@MainActor
struct RequestAnswersViewTests {
  @Test func upToThreeOptionsPreferOneRowInTheOrderOffered() {
    #expect(arrangements(of: [.rejectOnce, .allowOnce]) == [[[0, 1]], [[1], [0]]])
    #expect(
      arrangements(of: [.allowOnce, .allowAlways, .rejectAlways]) == [
        [[0, 1, 2]], [[0, 1], [2]],
      ]
    )
  }

  @Test func fourOptionsAllowInTheFirstRowAndRejectInTheSecond() {
    #expect(
      arrangements(of: [.allowOnce, .allowAlways, .rejectOnce, .rejectAlways])
        == [[[0, 1], [2, 3]]]
    )
  }

  @Test func optionsOfferedInAnotherOrderAreStillGroupedByWhatTheyAnswer() {
    #expect(
      arrangements(of: [.rejectOnce, .allowOnce, .rejectAlways, .allowAlways])
        == [[[1, 3], [0, 2]]]
    )
  }

  @Test func aRowHoldsEveryOptionThatAnswersTheSame() {
    #expect(
      arrangements(of: [.allowOnce, .allowAlways, .allowAlways, .rejectOnce, .rejectAlways])
        == [[[0, 1, 2], [3, 4]]]
    )
  }

  @Test func optionsThatAllAnswerTheSameHaveOnlyOneRow() {
    #expect(arrangements(of: [.allowOnce, .allowAlways]) == [[[0, 1]]])
    #expect(
      arrangements(of: [.allowOnce, .allowOnce, .allowAlways, .allowAlways]) == [[[0, 1, 2, 3]]]
    )
  }

  @Test func noOptionsHaveOneEmptyRow() {
    #expect(arrangements(of: []) == [[[]]])
  }

  private func arrangements(of kinds: [PermissionOptionKind]) -> [[[Int]]] {
    let options = kinds.indices.map { index in
      PermissionOption(
        identifier: String(index), name: String(index), kind: kinds[index],
        isApproval: [.allowOnce, .allowAlways].contains(kinds[index]), canBeChosen: true,
        takesNote: false, key: nil)
    }
    return RequestAnswersView(options: options, hasBeenRead: true) { _ in }.arrangements
  }
}
