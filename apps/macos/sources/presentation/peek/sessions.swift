import Bridge
import SwiftUI

struct PeekSessionsView: View {
  let model: NotchModel
  let group: PeekGroup

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      HStack(spacing: ThemeSpacing.rowItem) {
        TileView(tile: group.agent, size: .regular)
          .accessibilityHidden(true)
        Text(verbatim: group.agent.displayName)
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
        Text("\(Int(group.sessionCount))")
          .font(ThemeTypography.label)
          .foregroundStyle(ThemeColors.textTertiary)
          .rollingDigits(Double(group.sessionCount))
          .accessibilityLabel(Text("\(Int(group.sessionCount)) sessions"))
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .accessibilityElement(children: .combine)
      .accessibilityAddTraits(.isHeader)
      if !group.limits.isEmpty {
        PlanLimitsView(limits: group.limits)
          .padding(.horizontal, ThemeSpacing.listRowEdge)
      }
      ForEach(group.entries, id: \.anchor) { entry in
        switch entry {
        case .session(let row):
          sessionRow(row)
        case .project(let project):
          ProjectRowView(project: project, accent: model.accent) {
            model.toggle(project)
          }
          .id(entry.anchor)
          ForEach(project.rows, id: \.identifier) { row in
            sessionRow(row)
              .padding(.leading, ThemeSpacing.projectIndent)
          }
        }
      }
    }
  }

  private func sessionRow(_ row: SessionRow) -> some View {
    SessionRowView(
      row: row,
      accent: model.accent,
      nameField: SessionNameFieldView.of(row, in: model)
    ) {
      model.open(row)
    }
    .id(AnyHashable(row.identifier))
  }
}

extension PeekEntry {
  var anchor: AnyHashable {
    switch self {
    case .session(let row): AnyHashable(row.identifier)
    case .project(let project): AnyHashable(project.summary.project)
    }
  }
}
