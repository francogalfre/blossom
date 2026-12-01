import Bridge
import SwiftUI

@MainActor
enum SpokenSelection {
  static func sentence(of row: SessionRow) -> String {
    let title = row.title ?? String(localized: "Untitled session")
    let said = SpokenAnnouncement.sentence(title, StatusIconView.words(of: row.badge))
    guard let secondLine = SessionRowView.secondLine(of: row) else { return said }
    return SpokenAnnouncement.sentence(said, secondLine)
  }

  static func sentence(of result: CommandResult, in group: Bridge.CommandGroup) -> String {
    let words = CommandResultView.words(of: result)
    let owner: String? =
      switch group.kind {
      case .plugin(let tile): tile.displayName
      case .waitingForYou, .sessions, .blossom: result.agent?.displayName
      }
    guard let owner else { return words }
    return SpokenAnnouncement.sentence(owner, words)
  }
}
