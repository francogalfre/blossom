import Bridge
import CoreGraphics
import Observation

@MainActor
@Observable
public final class NotchModel {
  public var notchSize = CGSize.zero
  private var mode = Mode.idle
  private var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  private var playedCueNumber: UInt64?
  private let canAnswer: () -> Bool
  private let send: (Intent) -> Void
  private let report: (Signal) -> Void
  private let play: (Cue) -> Void

  public init(
    canAnswer: @escaping () -> Bool,
    send: @escaping (Intent) -> Void,
    report: @escaping (Signal) -> Void,
    play: @escaping (Cue) -> Void
  ) {
    self.canAnswer = canAnswer
    self.send = send
    self.report = report
    self.play = play
  }

  var isHidden: Bool {
    mode == .hidden
  }

  var visibleEar: Ear? {
    isHidden || ear.tiles.isEmpty ? nil : ear
  }

  var shownRequest: ShownRequest? {
    guard case .panel(.request(let request)) = mode else { return nil }
    return request
  }

  var shownToast: Toast? {
    guard case .toast(let toast) = mode else { return nil }
    return toast
  }

  var form: ShellForm {
    switch mode {
    case .hidden, .idle, .live, .panel(.peek), .panel(.detail): .ear
    case .toast: .toast
    case .panel(.request): .panel
    }
  }

  public func show(_ snapshot: Snapshot) {
    mode = snapshot.mode
    ear = snapshot.ear
    if let cue = snapshot.cue, cue.number != playedCueNumber {
      playedCueNumber = cue.number
      play(cue)
    }
  }

  public func pointerEngaged() {
    send(.engagePointer)
  }

  func answer(_ request: PendingRequest, with option: PermissionOption) {
    guard canAnswer() else { return }
    send(
      .resolveRequest(
        requestIdentifier: request.identifier,
        optionIdentifier: option.identifier
      )
    )
  }

  func showNextRequest() {
    send(.showNextRequest)
  }

  func putOff() {
    send(.putOffRequest)
  }

  func toastHeld(_ toast: Toast) {
    report(.toastElapsed(toastIdentifier: toast.identifier))
  }
}
