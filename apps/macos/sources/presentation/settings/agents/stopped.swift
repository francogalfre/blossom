import Bridge
import SwiftUI

struct StoppedAdapterView: View {
  let name: String
  let reason: StopReason
  let startAgain: () -> Void

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      Text(reason.sentence)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      Spacer(minLength: 0)
      WindowButtonView(title: "Start again", isPrimary: false, action: startAgain)
        .accessibilityLabel("Start \(name) again")
    }
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.stoppedVertical)
    .background(
      ThemeWindowColors.controlFill,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
  }
}
