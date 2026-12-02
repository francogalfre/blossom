import Bridge
import SwiftUI

struct PeekProjectView: View {
  let model: NotchModel
  let project: PeekProject

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.listRow) {
      if project.isFolded {
        FoldedProjectView(project: project, accent: model.accent) {
          model.toggle(project)
        }
        .id(AnyHashable(project.name))
      } else {
        heading
      }
      ForEach(project.members, id: \.row.identifier) { member in
        SessionRowView(
          row: member.row,
          accent: model.accent,
          tile: member.agent,
          nameField: SessionNameFieldView.of(member.row, in: model)
        ) {
          model.open(member.row)
        }
        .id(AnyHashable(member.row.identifier))
      }
    }
  }

  private var heading: some View {
    HStack(alignment: .firstTextBaseline, spacing: ThemeSpacing.rowBranch) {
      Text(verbatim: PeekProjectWords.name(of: project))
        .font(ThemeTypography.projectName)
        .foregroundStyle(ThemeColors.text)
        .layoutPriority(1)
      Text(verbatim: PeekProjectWords.count(of: project))
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeColors.textSecondary)
        .rollingDigits(Double(project.sessionCount))
    }
    .lineLimit(1)
    .padding(.horizontal, ThemeSpacing.listRowEdge)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: PeekProjectWords.spoken(of: project)))
    .accessibilityAddTraits(.isHeader)
  }
}
