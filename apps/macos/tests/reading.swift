import Bridge
import Testing

@testable import Presentation

@MainActor
struct DescriptionReadingTests {
  @Test func aDescriptionThatFitsLetsKeysApproveOnceItIsMeasured() {
    var reading = DescriptionReading()
    #expect(!reading.letsKeysApprove("first"))

    reading.measure("first", contentHeight: 40, visibleHeight: 40, contentBottom: 40)

    #expect(reading.letsKeysApprove("first"))
    #expect(!reading.asksToScroll("first"))
    #expect(!reading.letsKeysApprove("second"))
  }

  @Test func aDescriptionThatOverflowsLetsKeysApproveOnlyAfterItsEndWasShown() {
    var reading = DescriptionReading()
    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 400)
    #expect(!reading.letsKeysApprove("first"))
    #expect(reading.asksToScroll("first"))

    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 300)
    #expect(!reading.letsKeysApprove("first"))

    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 160)
    #expect(reading.letsKeysApprove("first"))

    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 400)
    #expect(reading.letsKeysApprove("first"))
    #expect(!reading.asksToScroll("first"))
  }

  @Test func anotherRequestIsReadFromTheStart() {
    var reading = DescriptionReading()
    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 160)

    reading.measure("second", contentHeight: 400, visibleHeight: 160, contentBottom: 400)
    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 400)

    #expect(!reading.letsKeysApprove("first"))
  }

  @Test func theNotesSayWhatWasCutWhatIsBelowAndWhatIsMarked() {
    let plain = RequestDescription(parts: [], isCut: false, hasMarks: false)
    let everything = RequestDescription(parts: [], isCut: true, hasMarks: true)

    #expect(RequestNotesView.notes(of: plain, asksToScroll: false).isEmpty)
    #expect(
      RequestNotesView.notes(of: plain, asksToScroll: true) == [
        "More below. Allow waits until you scroll to the end."
      ]
    )
    #expect(
      RequestNotesView.notes(of: everything, asksToScroll: true) == [
        "Too long to show whole, so it cannot be allowed here. Answer it in the agent.",
        "A shaded code stands for a character that would not show. An underlined letter may not be what it looks like.",
      ]
    )
  }

  @Test func anOptionThatAllowsIsNotAnsweredUntilTheDescriptionWasReadNorOneThatCannotBeChosen() {
    let options = [
      option("allow", .allowOnce, canBeChosen: true),
      option("reject", .rejectOnce, canBeChosen: true),
      option("always", .allowAlways, canBeChosen: false),
    ]
    let unread = RequestAnswersView(options: options, hasBeenRead: false) { _ in }
    let read = RequestAnswersView(options: options, hasBeenRead: true) { _ in }

    #expect(options.indices.map(unread.key(at:)) == [nil, Self.reject, nil])
    #expect(options.indices.map(read.key(at:)) == [Self.allow, Self.reject, nil])
    #expect(options.indices.map(unread.canBeClicked(at:)) == [false, true, false])
    #expect(options.indices.map(read.canBeClicked(at:)) == [true, true, false])
  }

  @Test func aMeasureBeforeTheTextIsLaidOutNeverCountsAsRead() {
    var reading = DescriptionReading()
    reading.measure("first", contentHeight: 0, visibleHeight: 160, contentBottom: 0)
    reading.measure("first", contentHeight: 400, visibleHeight: 160, contentBottom: 400)

    #expect(!reading.letsKeysApprove("first"))
    #expect(reading.asksToScroll("first"))
  }

  @Test func aMarkedPartIsIsolatedSoItReordersNothingAroundIt() {
    #expect(RequestDescriptionView.isolated("\u{5d0}") == "\u{2068}\u{5d0}\u{2069}")
  }

  private static let allow = AnswerKey(character: "a", holdsShift: false)
  private static let reject = AnswerKey(character: "d", holdsShift: false)

  private func option(
    _ identifier: String,
    _ kind: PermissionOptionKind,
    canBeChosen: Bool
  ) -> PermissionOption {
    let isApproval = kind == .allowOnce || kind == .allowAlways
    let key: AnswerKey? =
      switch kind {
      case .allowOnce: canBeChosen ? Self.allow : nil
      case .rejectOnce: canBeChosen ? Self.reject : nil
      case .allowAlways, .rejectAlways: nil
      }
    return PermissionOption(
      identifier: identifier,
      name: identifier,
      kind: kind,
      isApproval: isApproval,
      canBeChosen: canBeChosen,
      takesNote: false,
      key: key
    )
  }
}
