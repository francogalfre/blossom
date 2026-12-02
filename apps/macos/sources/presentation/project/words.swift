import Bridge
import Foundation

@MainActor
enum ProjectWords {
  static func count(of summary: ProjectSummary) -> String {
    let count = Int(summary.sessionCount)
    return summary.isRun
      ? String(localized: "· \(count) runs") : String(localized: "· \(count) sessions")
  }

  static func state(of summary: ProjectSummary) -> String {
    switch summary.badge {
    case nil:
      guard let stage = summary.stage else { return StatusIconView.words(of: nil) }
      return String(localized: "\(Int(stage.position)) of \(Int(stage.count))")
    case .failed:
      return String(localized: "\(Int(summary.failedCount)) failed")
    case .needsYou, .done:
      return StatusIconView.words(of: summary.badge)
    }
  }

  static func spoken(of summary: ProjectSummary) -> String {
    let count = Int(summary.sessionCount)
    let counted =
      summary.isRun
      ? String(localized: "\(summary.project.name), \(count) runs")
      : String(localized: "\(summary.project.name), \(count) sessions")
    let openness = summary.isOpen ? String(localized: "Open") : String(localized: "Closed")
    return SpokenAnnouncement.sentence(
      SpokenAnnouncement.sentence(counted, state(of: summary)),
      openness
    )
  }
}
