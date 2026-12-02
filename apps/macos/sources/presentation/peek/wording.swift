import Bridge
import Foundation

@MainActor
enum PeekProjectWords {
  private static let secondsInADay: UInt64 = 86_400
  private static let daysSaidAsYesterday: UInt64 = 1

  static func name(of project: PeekProject) -> String {
    switch project.name {
    case .known(let name): name
    case .unknown: String(localized: "No project")
    }
  }

  static func count(of project: PeekProject) -> String {
    let count = Int(project.sessionCount)
    guard let branch = project.branch else { return String(localized: "\(count)") }
    return String(localized: "\(branch) · \(count)")
  }

  static func folded(of project: PeekProject, at now: Date = Date()) -> String {
    let sessions = String(localized: "\(Int(project.sessionCount)) sessions")
    guard let finished = project.finishedAtEpochMilliseconds else { return sessions }
    return String(localized: "\(sessions), \(done(since: finished, at: now))")
  }

  static func spoken(of project: PeekProject) -> String {
    let name = name(of: project)
    guard project.isFolded else {
      return SpokenAnnouncement.sentence(
        name,
        String(localized: "\(Int(project.sessionCount)) sessions")
      )
    }
    let openness = project.isOpen ? String(localized: "Open") : String(localized: "Closed")
    return SpokenAnnouncement.sentence(
      SpokenAnnouncement.sentence(name, folded(of: project)),
      openness
    )
  }

  private static func done(since finished: UInt64, at now: Date) -> String {
    let seconds = UInt64(max(now.timeIntervalSince(Date(epochMilliseconds: finished)), 0))
    let days = seconds / secondsInADay
    if days == 0 {
      return String(localized: "done \(ToastMessageView.worked(seconds)) ago")
    }
    if days == daysSaidAsYesterday {
      return String(localized: "done yesterday")
    }
    return String(localized: "done \(Int(days)) days ago")
  }
}
