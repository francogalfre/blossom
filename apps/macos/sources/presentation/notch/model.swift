import Bridge
import CoreGraphics
import Observation

@MainActor
@Observable
public final class NotchModel {
  public var notchSize = CGSize.zero
  private var mode = Mode.idle
  private var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  private let canAnswer: () -> Bool
  private let send: (Intent) -> Void

  public init(canAnswer: @escaping () -> Bool, send: @escaping (Intent) -> Void) {
    self.canAnswer = canAnswer
    self.send = send
  }

  var visibleEar: Ear? {
    mode == .hidden || ear.tiles.isEmpty ? nil : ear
  }

  var shownRequest: ShownRequest? {
    guard case .panel(.request(let request)) = mode else { return nil }
    return request
  }

  public func show(_ snapshot: Snapshot) {
    mode = snapshot.mode
    ear = snapshot.ear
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
}
