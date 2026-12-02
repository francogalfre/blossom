import Bridge
import SwiftUI

extension StopReason {
  var sentence: LocalizedStringKey {
    switch self {
    case .commandNotFound:
      "Blossom could not find its command in the folders it searches."
    case .launchFailed:
      "Its command was found and could not be started."
    case .incompatibleVersion:
      "It speaks a version of the protocol that this Blossom does not."
    case .invalidManifest:
      "It introduced itself in a way Blossom could not read."
    case .tooManyAgents:
      "It brought more agents than Blossom keeps for one adapter."
    case .manifestOverdue:
      "It did not introduce itself in time."
    case .exited:
      "It stopped running."
    case .tooManySessions:
      "It started more sessions than Blossom keeps for one agent."
    case .tooManyRequests:
      "It asked more at once than Blossom keeps for one agent."
    case .stoppedReading:
      "It stopped reading what Blossom sends it."
    case .packageNotFound:
      "Blossom has no package of it, neither in the app nor from the catalog."
    case .revoked:
      "Blossom's maintainer withdrew this version from the catalog, so it does not start."
    }
  }
}
