import Bridge
import CoreGraphics
import Observation

@MainActor
@Observable
public final class NotchModel {
  public var notchSize = CGSize.zero
  private(set) var ear = Ear(tiles: [], overflowCount: 0, badge: nil)
  private(set) var requests: [PendingRequest] = []
  private var shownRequestIdentifier: String?
  private var isRequestPanelOpen = false
  private let send: (Intent) -> Void

  public init(send: @escaping (Intent) -> Void) {
    self.send = send
  }

  var shownRequest: PendingRequest? {
    shownRequestIndex.map { requests[$0] }
  }

  var shownRequestPosition: Int? {
    shownRequestIndex.map { $0 + 1 }
  }

  var nextRequest: PendingRequest? {
    guard let shownRequestIndex, requests.count > 1 else { return nil }
    return requests[(shownRequestIndex + 1) % requests.count]
  }

  public func show(_ snapshot: Snapshot) {
    let hasNewRequest = snapshot.requests.contains { request in
      !requests.contains { $0.identifier == request.identifier }
    }
    ear = snapshot.ear
    requests = snapshot.requests
    if !requests.contains(where: { $0.identifier == shownRequestIdentifier }) {
      shownRequestIdentifier = requests.first?.identifier
    }
    isRequestPanelOpen = !requests.isEmpty && (isRequestPanelOpen || hasNewRequest)
  }

  public func pointerEngaged() {
    isRequestPanelOpen = !requests.isEmpty
  }

  func answer(_ request: PendingRequest, with option: PermissionOption) {
    send(
      .resolveRequest(
        requestIdentifier: request.identifier,
        optionIdentifier: option.identifier
      )
    )
  }

  func showNextRequest() {
    shownRequestIdentifier = nextRequest?.identifier ?? shownRequestIdentifier
  }

  func putOff() {
    isRequestPanelOpen = false
  }

  private var shownRequestIndex: Int? {
    guard isRequestPanelOpen else { return nil }
    return requests.firstIndex { $0.identifier == shownRequestIdentifier }
  }
}
