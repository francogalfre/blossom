import Bridge
import SwiftUI

struct StageIconView: View {
  let status: StageStatus

  var body: some View {
    switch status {
    case .working, .completed, .failed:
      StatusIconView(badge: Self.badge(of: status), fraction: nil)
    case .pending, .skipped:
      Circle()
        .fill(ThemeColors.textTertiary)
        .frame(width: ThemeSizes.stepDot, height: ThemeSizes.stepDot)
        .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
        .accessibilityHidden(true)
    }
  }

  static func badge(of status: StageStatus) -> Badge? {
    switch status {
    case .completed: .done
    case .failed: .failed
    case .working, .pending, .skipped: nil
    }
  }

  static func words(of status: StageStatus) -> String {
    switch status {
    case .working, .completed, .failed: StatusIconView.words(of: badge(of: status))
    case .pending: String(localized: "Waiting")
    case .skipped: String(localized: "Skipped")
    }
  }
}
