import Bridge
import SwiftUI

struct PlanLimitShareView: View {
  let limit: PlanLimit

  var body: some View {
    if limit.isPastTheThreshold {
      ChipView(
        verbatim: PlanLimitPhrases.share(of: limit),
        color: ThemeColors.needsYou,
        border: ThemeColors.needsYouChipBorder
      )
    } else {
      Text(verbatim: PlanLimitPhrases.share(of: limit))
        .font(ThemeTypography.label)
        .foregroundStyle(ThemeColors.textTertiary)
        .lineLimit(1)
    }
  }
}
