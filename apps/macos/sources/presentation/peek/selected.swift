import Bridge
import SwiftUI

@MainActor
struct PeekSelected {
  let anchor: AnyHashable
  let sentence: String
  let isASession: Bool

  static func find(in peek: Peek) -> PeekSelected? {
    switch peek.listing {
    case .agents(let groups):
      return find(in: groups.flatMap(\.entries))
    case .projects(let projects, _):
      return find(in: projects)
    }
  }

  private static func find(in entries: [PeekEntry]) -> PeekSelected? {
    for entry in entries {
      switch entry {
      case .session(let row) where row.isSelected:
        return session(row)
      case .project(let project) where project.isSelected:
        return PeekSelected(
          anchor: entry.anchor,
          sentence: ProjectWords.spoken(of: project.summary),
          isASession: false
        )
      case .project(let project):
        if let row = project.rows.first(where: \.isSelected) {
          return session(row)
        }
      case .session:
        break
      }
    }
    return nil
  }

  private static func find(in projects: [PeekProject]) -> PeekSelected? {
    for project in projects {
      if project.isSelected {
        return PeekSelected(
          anchor: AnyHashable(project.name),
          sentence: PeekProjectWords.spoken(of: project),
          isASession: false
        )
      }
      if let member = project.members.first(where: \.row.isSelected) {
        return session(member.row)
      }
    }
    return nil
  }

  private static func session(_ row: SessionRow) -> PeekSelected {
    PeekSelected(
      anchor: AnyHashable(row.identifier),
      sentence: SpokenSelection.sentence(of: row),
      isASession: true
    )
  }
}
