import Bridge
import Foundation

@MainActor
enum InboxWords {
  private static let secondsInAMinute: UInt64 = 60

  static func heading(of row: InboxRow) -> String {
    let agent = row.agent.displayName
    let run = row.title ?? agent
    switch row.matter {
    case .request(let request, _):
      return asking(of: request)
    case .waiting:
      return String(localized: "\(agent) is waiting for you")
    case .done(let uncommittedFiles, _):
      if row.isRun {
        return String(localized: "\(run) finished")
      }
      guard uncommittedFiles > 0 else { return String(localized: "\(agent) finished") }
      let files = String(localized: "\(Int(uncommittedFiles)) files not committed")
      return String(localized: "\(agent) finished, \(files)")
    case .failed:
      guard row.isRun else { return String(localized: "\(agent) failed") }
      guard let branch = row.branch else { return String(localized: "\(run) failed") }
      return String(localized: "\(run) failed on \(branch)")
    }
  }

  static func detail(of row: InboxRow) -> String {
    let stopped: String? =
      if case .failed(_, let stage?) = row.matter {
        String(
          localized: "stopped at \(stage.name), \(Int(stage.position)) of \(Int(stage.count))")
      } else {
        nil
      }
    let title = row.isRun ? nil : row.title
    let commits: String? =
      if case .done(_, let commits) = row.matter, commits > 0 {
        String(localized: "\(Int(commits)) new commits")
      } else {
        nil
      }
    let parts = [row.project, stopped ?? title, commits, choices(of: row)].compactMap { $0 }
    return parts.isEmpty
      ? String(localized: "Untitled session") : parts.joined(separator: " · ")
  }

  static func age(since epochMilliseconds: UInt64, at now: Date) -> String {
    let seconds = UInt64(max(now.timeIntervalSince(Date(epochMilliseconds: epochMilliseconds)), 0))
    guard seconds >= secondsInAMinute else { return String(localized: "now") }
    return ToastMessageView.worked(seconds)
  }

  static func spoken(of row: InboxRow) -> String {
    SpokenAnnouncement.sentence(heading(of: row), detail(of: row))
  }

  private static func asking(of request: PendingRequest) -> String {
    let agent = request.agent.displayName
    switch request.kind {
    case .permission(_, _, let content):
      switch content {
      case .command: return String(localized: "\(agent) wants to run a command")
      case .changes: return String(localized: "\(agent) wants to change files")
      case .plan: return String(localized: "\(agent) asks to follow a plan")
      case nil: return String(localized: "\(agent) needs permission")
      }
    case .question(let questions):
      guard let question = questions.first, questions.count == 1 else {
        return String(localized: "\(agent) asks \(questions.count) questions")
      }
      return String(localized: "\(agent) asks: \(question.text)")
    }
  }

  private static func choices(of row: InboxRow) -> String? {
    guard case .request(let request, _) = row.matter,
      case .question(let questions) = request.kind,
      let question = questions.first, questions.count == 1, !question.options.isEmpty
    else {
      return nil
    }
    return String(localized: "\(question.options.count) choices")
  }
}
