import Bridge
import SwiftUI

struct AdapterActivityView: View {
  let activity: AdapterActivity

  var body: some View {
    switch activity {
    case .off:
      AdapterStateView(label: "Off", color: AnyShapeStyle(ThemeWindowColors.textTertiary))
    case .starting:
      AdapterStateView(label: "Starting")
    case .idle:
      AdapterStateView(label: "Idle")
    case .active(let sessionCount):
      AdapterStateView(label: "\(Int(sessionCount)) sessions")
    case .stopped:
      ChipView(
        label: "Stopped",
        color: ThemeColors.failed,
        border: ThemeColors.failedChipBorder
      )
    }
  }
}
