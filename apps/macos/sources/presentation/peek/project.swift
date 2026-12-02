import Bridge
import SwiftUI

struct ProjectRowView: View {
  let project: ProjectRow
  let accent: Accent
  let toggle: () -> Void
  @State private var isUnderThePointer = false

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    Button(action: toggle) {
      HStack(spacing: ThemeSpacing.rowItem) {
        StatusIconView(badge: project.summary.badge, fraction: nil)
        ProjectTitleView(summary: project.summary)
        Spacer(minLength: ThemeSpacing.rowItem)
        ProjectUrgencyView(summary: project.summary)
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: ThemeSizes.row)
      .background(
        isUnderThePointer || project.isSelected ? ThemeColors.raised : ThemeColors.notch,
        in: shape
      )
      .overlay {
        if project.isSelected {
          shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing)
        }
      }
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .onHover { isUnderThePointer = $0 }
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: ProjectWords.spoken(of: project.summary)))
    .accessibilityAddTraits(.isButton)
    .accessibilityAddTraits(project.isSelected ? .isSelected : [])
  }
}
