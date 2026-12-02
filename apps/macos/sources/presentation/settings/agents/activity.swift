import Bridge
import SwiftUI

struct AdapterActivityView: View {
  let activity: AdapterActivity

  var body: some View {
    switch activity {
    case .off:
      label("Off", in: ThemeWindowColors.textTertiary)
    case .starting:
      label("Starting", in: ThemeWindowColors.textSecondary)
    case .idle:
      label("Idle", in: ThemeWindowColors.textSecondary)
    case .active(let sessionCount):
      label("\(Int(sessionCount)) sessions", in: ThemeWindowColors.textSecondary)
    case .stopped:
      ChipView(
        label: "Stopped",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
    }
  }

  private func label(_ text: LocalizedStringKey, in color: some ShapeStyle) -> some View {
    Text(text)
      .font(ThemeTypography.caption)
      .foregroundStyle(color)
      .fixedSize()
  }
}
