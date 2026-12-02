import Bridge
import SwiftUI

@MainActor
struct PeekSelected {
  let anchor: AnyHashable
  let sentence: String

  static func find(in peek: Peek) -> PeekSelected? {
    for entry in peek.groups.flatMap(\.entries) {
      switch entry {
      case .session(let row) where row.isSelected:
        return PeekSelected(anchor: entry.anchor, sentence: SpokenSelection.sentence(of: row))
      case .project(let project) where project.isSelected:
        return PeekSelected(
          anchor: entry.anchor, sentence: ProjectWords.spoken(of: project.summary))
      case .project(let project):
        if let row = project.rows.first(where: \.isSelected) {
          return PeekSelected(
            anchor: AnyHashable(row.identifier), sentence: SpokenSelection.sentence(of: row))
        }
      case .session:
        break
      }
    }
    return nil
  }
}
