import Bridge

enum ReplyOutcome {
  case sent
  case paused
  case unwritten
  case full
}

enum ReplyRefusals {
  static func sentence(of outcome: ReplyOutcome) -> String? {
    switch outcome {
    case .sent, .paused: nil
    case .unwritten: String(localized: "Not sent: write something, 64 KiB at most.")
    case .full: String(localized: "Not sent: 8 prompts already wait. Remove one first.")
    }
  }

  static func sentence(of failure: ActingRefusal, agent: String) -> String {
    switch failure {
    case .held:
      String(
        localized:
          "Not sent: another process holds this session, such as the terminal it is open in. Reply there."
      )
    case .unknown: String(localized: "Not sent: \(agent) does not know this session any more.")
    case .unable, .crowded:
      String(localized: "Not sent: \(agent) cannot take a prompt for this session.")
    case .refused: String(localized: "Not sent: \(agent) refused it.")
    case .unanswered: String(localized: "\(agent) did not answer within 30 seconds.")
    case .unusableFolder: String(localized: "\(agent) cannot work in that folder.")
    case .lost:
      String(
        localized: "The adapter of \(agent) stopped before it answered. Nothing is sent again.")
    }
  }
}
