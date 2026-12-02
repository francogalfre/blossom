import Bridge
import SwiftUI

struct DetailLimitsView: View {
  let limits: [PlanLimit]

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
      ForEach(Array(limits.enumerated()), id: \.offset) { _, limit in
        HStack(spacing: ThemeSpacing.chipItem) {
          PlanLimitShareView(limit: limit)
          Text("resets in \(PlanLimitPhrases.reset(of: limit))")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
        }
      }
    }
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: PlanLimitPhrases.spoken(of: limits)))
  }
}
