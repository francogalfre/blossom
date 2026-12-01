import Bridge
import SwiftUI

struct StepRowView: View {
  private static let anHour = Duration.seconds(3600)

  let step: Step
  let isCounting: Bool

  var body: some View {
    HStack(spacing: ThemeSpacing.rowItem) {
      icon
      Text(verbatim: step.content)
        .font(ThemeTypography.body)
        .foregroundStyle(step.status == .working ? ThemeColors.text : ThemeColors.textSecondary)
        .lineLimit(1)
      Spacer(minLength: ThemeSpacing.rowItem)
      time
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
    }
    .frame(height: ThemeSizes.stepRow)
    .clipped()
    .accessibilityElement(children: .combine)
  }

  @ViewBuilder private var icon: some View {
    switch step.status {
    case .working:
      StatusIconView(badge: nil, fraction: nil)
    case .completed:
      StatusIconView(badge: .done, fraction: nil)
    case .failed:
      StatusIconView(badge: .failed, fraction: nil)
    case .pending:
      Color.clear
        .frame(width: ThemeSizes.statusIcon, height: ThemeSizes.statusIcon)
        .accessibilityElement()
        .accessibilityLabel(Text("Pending"))
    }
  }

  @ViewBuilder private var time: some View {
    switch (step.status, step.beganAt, step.endedAt) {
    case (.working, let beganAt?, _) where isCounting:
      Text(beganAt, style: .timer)
    case (.completed, let beganAt?, let endedAt?), (.failed, let beganAt?, let endedAt?):
      Text(verbatim: StepRowView.duration(from: beganAt, to: endedAt))
    default:
      EmptyView()
    }
  }

  static func duration(from beganAt: Date, to endedAt: Date) -> String {
    let elapsed = Duration.seconds(Int(max(endedAt.timeIntervalSince(beganAt), 0)))
    let pattern: Duration.TimeFormatStyle.Pattern =
      elapsed < anHour ? .minuteSecond : .hourMinuteSecond
    return elapsed.formatted(.time(pattern: pattern))
  }
}
