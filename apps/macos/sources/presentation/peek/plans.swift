import Bridge
import SwiftUI

struct AgentPlanLimitsView: View {
  let line: PeekLimits

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      TileView(tile: line.agent, size: .regular)
        .accessibilityHidden(true)
      Text(verbatim: line.agent.displayName)
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textSecondary)
        .lineLimit(1)
      Spacer(minLength: ThemeSpacing.rowItem)
      PlanLimitsView(limits: line.limits)
    }
    .padding(.horizontal, ThemeSpacing.listRowEdge)
    .accessibilityElement(children: .combine)
  }
}
