import Bridge
import SwiftUI

struct ToastMessageView: View {
  private static let secondsInAMinute: UInt64 = 60
  private static let minutesInAnHour = 60

  let model: NotchModel
  let toast: Toast

  var body: some View {
    VStack(spacing: ThemeSpacing.toastLine) {
      Text(verbatim: Self.title(of: toast))
        .font(ThemeTypography.title)
        .foregroundStyle(ThemeColors.text)
      Text(verbatim: Self.line(of: toast))
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeColors.textSecondary)
    }
    .lineLimit(1)
    .frame(maxWidth: .infinity)
    .padding(.top, ThemeSpacing.toastTop)
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .padding(.bottom, ThemeSpacing.toastBottom)
    .accessibilityElement(children: .combine)
    .onChange(of: toast.identifier, initial: true) {
      SpokenAnnouncement.post(Self.title(of: toast), Self.line(of: toast))
    }
    .task(id: toast.isHeld ? nil : toast.identifier) {
      guard !toast.isHeld else { return }
      try? await Task.sleep(for: .milliseconds(toast.holdMilliseconds))
      guard !Task.isCancelled else { return }
      model.toastHeld(toast)
    }
  }

  static func title(of toast: Toast) -> String {
    if let limit = toast.limit {
      let window = PlanLimitPhrases.window(of: limit)
      return String(
        localized:
          "\(toast.agent.displayName) used \(Int(limit.usedPercent))% of its \(window) limit")
    }
    return switch (toast.badge, toast.workedSeconds) {
    case (.needsYou, _): String(localized: "\(toast.agent.displayName) needs you")
    case (.failed, _): String(localized: "\(toast.agent.displayName) failed")
    case (.done, .some(let seconds)):
      String(localized: "\(toast.agent.displayName) is done · \(worked(seconds))")
    case (.done, .none): String(localized: "\(toast.agent.displayName) is done")
    }
  }

  static func worked(_ seconds: UInt64) -> String {
    let minutes = Int(clamping: seconds / secondsInAMinute)
    let hours = minutes / minutesInAnHour
    let minutesPastTheHour = minutes % minutesInAnHour
    if minutes == 0 {
      return String(localized: "\(Int(clamping: seconds)) sec")
    }
    if hours == 0 {
      return String(localized: "\(minutes) min")
    }
    if minutesPastTheHour == 0 {
      return String(localized: "\(hours) hr")
    }
    return String(localized: "\(hours) hr \(minutesPastTheHour) min")
  }

  static func line(of toast: Toast) -> String {
    if let limit = toast.limit {
      return String(localized: "It resets in \(PlanLimitPhrases.reset(of: limit))")
    }
    if let stage = toast.stage {
      return String(localized: "Stopped at \(stage)")
    }
    if let line = toast.line {
      return line
    }
    return switch toast.badge {
    case .needsYou: String(localized: "It is waiting for you")
    case .failed: String(localized: "It stopped on an error")
    case .done:
      toast.isRun ? String(localized: "The run finished") : String(localized: "It is your turn")
    }
  }
}
