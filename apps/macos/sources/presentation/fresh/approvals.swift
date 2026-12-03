import Bridge
import SwiftUI

struct NewSessionApprovalsView: View {
  let model: NotchModel
  let approval: Approval

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      Text("Asks you before")
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .accessibilityHidden(true)
      Spacer(minLength: ThemeSpacing.rowItem)
      SegmentedView(
        label: "Asks you before",
        options: [(.askBeforeCommands, "Commands"), (.askBeforeEdits, "Every edit")],
        selection: Binding(
          get: { approval },
          set: { model.choose($0) }
        ),
        palette: .notch
      )
    }
  }
}
