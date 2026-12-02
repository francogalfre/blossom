import Bridge
import SwiftUI

struct PeekGroupingView: View {
  let model: NotchModel

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      Text("Grouped by")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      Spacer(minLength: ThemeSpacing.rowItem)
      SegmentedView(
        label: "Grouped by",
        options: [(.agent, "Agent"), (.project, "Project")],
        selection: Binding(
          get: { model.peekGrouping },
          set: { model.group(by: $0) }
        ),
        palette: .notch
      )
    }
    .padding(.top, ThemeSpacing.groupingTop)
    .padding(.horizontal, ThemeSpacing.panelEdge)
  }
}
