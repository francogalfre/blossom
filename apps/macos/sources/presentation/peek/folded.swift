import Bridge
import SwiftUI

struct FoldedProjectView: View {
  let project: PeekProject
  let accent: Accent
  let toggle: () -> Void
  @State private var isUnderThePointer = false

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    Button(action: toggle) {
      HStack(spacing: ThemeSpacing.rowBranch) {
        Image(systemName: project.isOpen ? ThemeSymbols.openProject : ThemeSymbols.closedProject)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textTertiary)
        Text(verbatim: PeekProjectWords.name(of: project))
          .font(ThemeTypography.projectName)
          .foregroundStyle(ThemeColors.text)
          .layoutPriority(1)
        Text(verbatim: PeekProjectWords.folded(of: project))
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.textSecondary)
        Spacer(minLength: ThemeSpacing.rowItem)
      }
      .lineLimit(1)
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
    .accessibilityLabel(Text(verbatim: PeekProjectWords.spoken(of: project)))
    .accessibilityAddTraits(.isButton)
    .accessibilityAddTraits(project.isSelected ? .isSelected : [])
  }
}
