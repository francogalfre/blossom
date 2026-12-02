import Bridge
import SwiftUI

struct PlanLimitsView: View {
  let limits: [PlanLimit]

  var body: some View {
    HStack(spacing: ThemeSpacing.chipItem) {
      ForEach(Array(limits.enumerated()), id: \.offset) { index, limit in
        if index > 0 {
          Text(verbatim: "·")
            .font(ThemeTypography.label)
            .foregroundStyle(ThemeColors.textTertiary)
        }
        PlanLimitShareView(limit: limit)
      }
    }
    .fixedSize()
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: PlanLimitPhrases.spoken(of: limits)))
  }
}
