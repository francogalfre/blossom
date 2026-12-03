import Bridge
import Foundation
import Testing

@testable import Presentation

@MainActor
struct PressingTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 0, green: 0, blue: 0),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private static let plain = RequestDescription(parts: [], isCut: false, hasMarks: false)

  @Test func theDigitKeyOfAFrenchKeyboardAnswersAQuestionWithOrWithoutShift() {
    var sent: [Intent] = []
    let unshifted = model(showing: question()) { sent.append($0) }
    let shifted = model(showing: question()) { sent.append($0) }

    #expect(!unshifted.press(keystroke("a")))
    #expect(unshifted.press(keystroke("&", digitPosition: 1)))
    #expect(shifted.press(keystroke("2", digitPosition: 2, holdsShift: true)))

    #expect(
      sent == [
        .answerQuestions(
          requestIdentifier: "asked", answers: [.chosen(optionIdentifier: "postgres")]),
        .answerQuestions(
          requestIdentifier: "asked", answers: [.chosen(optionIdentifier: "sqlite")]),
      ]
    )
  }

  @Test func aLetterOfAKeyboardWithoutLatinLettersAnswersByItsLatinLetter() {
    var sent: [Intent] = []
    let model = model(showing: permission()) { sent.append($0) }
    measureAsFitting(model)

    #expect(model.press(keystroke("в", latin: "d")))

    #expect(sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "reject")])
  }

  @Test func aKeyThatAllowsAnswersNothingUntilTheWholeDescriptionWasShownAndSaysWhy() {
    var sent: [Intent] = []
    let model = model(showing: permission()) { sent.append($0) }

    #expect(model.press(keystroke("a")))
    #expect(sent.isEmpty)
    #expect(model.heldBackApprovalCount == 1)

    measureAsFitting(model)
    #expect(model.press(keystroke("a")))

    #expect(sent == [.resolveRequest(requestIdentifier: "permitted", optionIdentifier: "allow")])
  }

  @Test func aKeyHeldWithCommandAnswersNothing() {
    var sent: [Intent] = []
    let model = model(showing: question()) { sent.append($0) }

    #expect(!model.press(keystroke("1", digitPosition: 1, holdsAnotherModifier: true)))
    #expect(sent.isEmpty)
  }

  @Test func theKeycapSaysTheKeyAsItIsDrawn() {
    #expect(AnswerLegend.text(of: AnswerKey(character: "a", holdsShift: true)) == "⇧A")
    #expect(AnswerLegend.text(of: AnswerKey(character: "3", holdsShift: false)) == "3")
  }

  private func model(showing request: PendingRequest, send: @escaping (Intent) -> Void)
    -> NotchModel
  {
    let model = NotchModel(
      isArmed: { _ in true },
      canAnswer: { _ in true },
      canBeChosen: { _ in false },
      send: send,
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    let shown = ShownRequest(
      request: request,
      position: 1,
      count: 1,
      nextAgent: nil,
      hasOpenedByItself: false,
      returnsToTheInbox: false
    )
    model.show(
      Snapshot(
        mode: .panel(panel: .request(request: shown)),
        ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: .needsYou),
        cue: nil,
        tap: nil,
        preferences: Preferences(
          opensAtLogin: false,
          screen: .builtIn,
          hidesInFullScreen: true,
          countsAppsThatFillTheScreen: false,
          hidesUntilNeeded: false,
          scheme: .system,
          accent: .sky,
          playsNeedsYouSound: true,
          playsFailedSound: true,
          playsDoneSound: true,
          playsHaptics: true,
          doneThreshold: .any,
          limitThreshold: .off,
          asksCommandLinesForLimits: false,
          commandShortcut: Shortcut(
            key: "Space",
            holdsCommand: false,
            holdsControl: false,
            holdsOption: true,
            holdsShift: false
          ),
          checksForUpdates: false,
          showsWhatRequestsWouldDo: true,
          showsWhatSessionsChanged: true,
          peekGrouping: .agent
        ),
        adapters: [],
        hasUnsavedConfiguration: false,
        catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
        adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
        repositories: .closed
      )
    )
    return model
  }

  private func measureAsFitting(_ model: NotchModel) {
    guard let request = model.shownRequest?.request else { return }
    model.measureDescription(of: request, contentHeight: 40, visibleHeight: 40, contentBottom: 40)
  }

  private func question() -> PendingRequest {
    PendingRequest(
      identifier: "asked",
      agent: Self.tile,
      source: RequestSource(adapterName: nil, position: nil, isLookalike: true),
      description: "Which database should I use?",
      kind: .question(questions: [
        AskedQuestion(
          text: "Which database should I use?",
          options: [
            QuestionOption(
              identifier: "postgres", name: "Postgres",
              key: AnswerKey(character: "1", holdsShift: false)),
            QuestionOption(
              identifier: "sqlite", name: "SQLite",
              key: AnswerKey(character: "2", holdsShift: false)),
          ],
          typingKey: nil
        )
      ])
    )
  }

  private func permission() -> PendingRequest {
    PendingRequest(
      identifier: "permitted",
      agent: Self.tile,
      source: RequestSource(adapterName: nil, position: nil, isLookalike: true),
      description: "rm -rf build",
      kind: .permission(
        description: Self.plain,
        options: [
          PermissionOption(
            identifier: "allow", name: "Allow", kind: .allowOnce, isApproval: true,
            canBeChosen: true, takesNote: false, key: AnswerKey(character: "a", holdsShift: false)),
          PermissionOption(
            identifier: "reject", name: "Reject", kind: .rejectOnce, isApproval: false,
            canBeChosen: true, takesNote: false, key: AnswerKey(character: "d", holdsShift: false)),
        ], content: nil)
    )
  }

  private func keystroke(
    _ typed: String,
    latin: String? = nil,
    digitPosition: UInt8? = nil,
    holdsShift: Bool = false,
    holdsAnotherModifier: Bool = false
  ) -> Keystroke {
    Keystroke(
      typed: typed,
      latin: latin,
      digitPosition: digitPosition,
      holdsShift: holdsShift,
      holdsAnotherModifier: holdsAnotherModifier
    )
  }
}
