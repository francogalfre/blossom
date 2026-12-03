import Bridge

enum NewSessionOutcome {
  case sent
  case paused
  case unwritten
  case agentless
  case folderless

  var sentence: String? {
    switch self {
    case .sent, .paused: nil
    case .unwritten: String(localized: "Not started: write what it should do, 64 KiB at most.")
    case .agentless: String(localized: "Not started: no agent can start a session now.")
    case .folderless: String(localized: "Not started: choose a folder first.")
    }
  }

  static func sentence(of refusal: ActingRefusal, agent: String) -> String {
    switch refusal {
    case .unable: String(localized: "Not started: \(agent) cannot start a session now.")
    case .refused: String(localized: "Not started: \(agent) refused it.")
    case .unknown: String(localized: "Not started: \(agent) named a session Blossom does not know.")
    case .crowded:
      String(localized: "Not started: Blossom already started 4 sessions that are still open.")
    case .lost:
      String(
        localized: "Not started: the adapter stopped before it answered. Nothing is sent again.")
    case .held, .unanswered, .unusableFolder:
      ReplyRefusals.sentence(of: refusal, agent: agent)
    }
  }
}
