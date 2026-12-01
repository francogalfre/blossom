import Bridge
import Testing

@testable import Presentation

@MainActor
struct NotchModelTests {
  private let first = NotchModelTests.request("first")
  private let second = NotchModelTests.request("second")
  private let third = NotchModelTests.request("third")
  private let allow = PermissionOption(identifier: "allow", name: "Allow once", kind: .allowOnce)

  @Test func aRequestThatArrivesOpensThePanelOnIt() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })

    model.show(snapshot(of: [first]))

    #expect(model.shownRequest == first)
    #expect(model.nextRequest == nil)
  }

  @Test func aRequestThatArrivesWhileThePanelIsOpenLeavesTheShownOne() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first]))

    model.show(snapshot(of: [first, second]))

    #expect(model.shownRequest == first)
    #expect(model.nextRequest == second)
  }

  @Test func aRequestThatArrivesAfterLaterIsTheOneShown() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first]))
    model.putOff()

    model.show(snapshot(of: [first, second]))

    #expect(model.shownRequest == second)
    #expect(model.shownRequestPosition == 2)
    #expect(model.nextRequest == first)
  }

  @Test func theRequestPutOffIsReachedWithTheNextOne() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first]))
    model.putOff()
    model.show(snapshot(of: [first, second]))

    model.showNextRequest()

    #expect(model.shownRequest == first)
    #expect(model.nextRequest == second)
  }

  @Test func theFirstOfSeveralRequestsThatArriveAfterLaterIsShown() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first]))
    model.putOff()

    model.show(snapshot(of: [first, second, third]))

    #expect(model.shownRequest == second)
  }

  @Test func laterKeepsThePanelClosedUntilARequestArrives() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first]))
    model.putOff()

    model.show(snapshot(of: [first]))

    #expect(model.shownRequest == nil)
  }

  @Test func openingThePanelAgainShowsTheRequestItShowed() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first, second]))
    model.showNextRequest()
    model.putOff()

    model.pointerEngaged()

    #expect(model.shownRequest == second)
  }

  @Test func theFirstPendingRequestFollowsTheOneAnswered() {
    let model = NotchModel(canAnswer: { true }, send: { _ in })
    model.show(snapshot(of: [first, second, third]))
    model.showNextRequest()

    model.show(snapshot(of: [first, third]))

    #expect(model.shownRequest == first)
    #expect(model.nextRequest == third)
  }

  @Test func anAnswerSendsTheOptionWhileAnswersAreNotPaused() {
    var sent: [Intent] = []
    let model = NotchModel(canAnswer: { true }, send: { sent.append($0) })
    model.show(snapshot(of: [first]))

    model.answer(first, with: allow)

    #expect(sent == [.resolveRequest(requestIdentifier: "first", optionIdentifier: "allow")])
  }

  @Test func anAnswerDuringThePauseSendsNothing() {
    var sent: [Intent] = []
    let model = NotchModel(canAnswer: { false }, send: { sent.append($0) })
    model.show(snapshot(of: [first, second]))

    model.answer(first, with: allow)

    #expect(sent.isEmpty)
  }

  @Test func thePauseStopsNeitherTheNextRequestNorLater() {
    let model = NotchModel(canAnswer: { false }, send: { _ in })
    model.show(snapshot(of: [first, second]))

    model.showNextRequest()

    #expect(model.shownRequest == second)

    model.putOff()

    #expect(model.shownRequest == nil)
  }

  private func snapshot(of requests: [PendingRequest]) -> Snapshot {
    Snapshot(
      ear: Ear(tiles: [], overflowCount: 0, badge: .needsYou),
      requests: requests,
      preferences: Preferences(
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
    )
  }

  private static func request(_ identifier: String) -> PendingRequest {
    let color = TileColor(red: 0, green: 0, blue: 0)
    return PendingRequest(
      identifier: identifier,
      agent: Tile(
        identifier: identifier,
        displayName: identifier,
        initials: identifier,
        background: color,
        foreground: color,
        logo: nil
      ),
      description: identifier,
      options: []
    )
  }
}
