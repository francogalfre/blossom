import Bridge
import Testing

@testable import Presentation

@MainActor
struct NotchModelTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 0, green: 0, blue: 0),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private let ear = Ear(tiles: [NotchModelTests.tile], overflowCount: 0, badge: .needsYou)
  private let request = PendingRequest(
    identifier: "first",
    agent: NotchModelTests.tile,
    description: "bun run test",
    options: []
  )
  private let allow = PermissionOption(identifier: "allow", name: "Allow once", kind: .allowOnce)

  @Test func theRequestOfTheModeIsTheOneShown() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    let shown = ShownRequest(
      request: request,
      position: 2,
      count: 3,
      nextAgent: Self.tile,
      hasOpenedByItself: true
    )

    model.show(snapshot(in: .panel(panel: .request(request: shown))))

    #expect(model.shownRequest == shown)
    #expect(model.visibleEar == ear)
  }

  @Test func noRequestIsShownOutsideTheRequestPanel() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })

    for mode in [Mode.idle, .live(agent: Self.tile), .panel(panel: .peek)] {
      model.show(snapshot(in: mode))

      #expect(model.shownRequest == nil)
      #expect(model.visibleEar == ear)
    }
  }

  @Test func theEarIsNotDrawnWhileHiddenOrWithoutTiles() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })

    model.show(snapshot(in: .hidden))

    #expect(model.visibleEar == nil)

    model.show(
      Snapshot(
        mode: .idle,
        ear: Ear(tiles: [], overflowCount: 0, badge: nil),
        preferences: preferences
      )
    )

    #expect(model.visibleEar == nil)
  }

  @Test func thePointerTheNextRequestAndLaterAreSentAsIntents() {
    var sent: [Intent] = []
    let model = NotchModel(canAnswer: { false }, send: { sent.append($0) })

    model.pointerEngaged()
    model.showNextRequest()
    model.putOff()

    #expect(sent == [.engagePointer, .showNextRequest, .putOffRequest])
  }

  @Test func anAnswerSendsTheOptionWhileAnswersAreNotPaused() {
    var sent: [Intent] = []
    let model = NotchModel(canAnswer: { true }, send: { sent.append($0) })

    model.answer(request, with: allow)

    #expect(sent == [.resolveRequest(requestIdentifier: "first", optionIdentifier: "allow")])
  }

  @Test func anAnswerDuringThePauseSendsNothing() {
    var sent: [Intent] = []
    let model = NotchModel(canAnswer: { false }, send: { sent.append($0) })

    model.answer(request, with: allow)

    #expect(sent.isEmpty)
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(mode: mode, ear: ear, preferences: preferences)
  }

  private var preferences: Preferences {
    Preferences(
      opensAtLogin: true,
      screen: .builtIn,
      hidesInFullScreen: true,
      hidesUntilNeeded: false,
      scheme: .system,
      accent: .bloom,
      playsNeedsYouSound: true,
      playsFailedSound: true,
      playsDoneSound: false,
      playsHaptics: true,
      commandShortcut: Shortcut(
        key: "Space",
        holdsCommand: false,
        holdsControl: false,
        holdsOption: true,
        holdsShift: false
      ),
      checksForUpdates: false
    )
  }
}
