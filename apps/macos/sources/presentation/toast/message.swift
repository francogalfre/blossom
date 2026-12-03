import Bridge
import SwiftUI

struct ToastMessageView: View {
  private static let secondsInAMinute: UInt64 = 60
  private static let minutesInAnHour = 60

  let model: NotchModel
  let toast: Toast

  var body: some View {
    if toast.replySessionIdentifier != nil {
      Button {
        model.openReply(from: toast)
      } label: {
        message
          .contentShape(Rectangle())
      }
      .buttonStyle(.pressing)
      .accessibilityHint(Text("Opens a field to reply"))
    } else {
      message
    }
  }

  private var message: some View {
    content
      .lineLimit(1)
      .frame(maxWidth: .infinity)
      .padding(.top, ThemeSpacing.toastTop)
      .padding(.horizontal, ThemeSpacing.panelEdge)
      .padding(.bottom, ThemeSpacing.toastBottom)
      .accessibilityElement(children: .ignore)
      .accessibilityLabel(Text(verbatim: Self.spoken(of: toast)))
      .onChange(of: toast.identifier, initial: true) {
        SpokenAnnouncement.say(Self.spoken(of: toast))
      }
      .task(id: toast.isHeld ? nil : toast.identifier) {
        guard !toast.isHeld else { return }
        try? await Task.sleep(for: .milliseconds(toast.holdMilliseconds))
        guard !Task.isCancelled else { return }
        model.toastHeld(toast)
      }
  }

  @ViewBuilder private var content: some View {
    switch toast.content {
    case .session, .limit, .automation:
      VStack(spacing: ThemeSpacing.toastLine) {
        HStack(spacing: ThemeSpacing.controlItem) {
          Text(verbatim: Self.title(of: toast))
            .font(ThemeTypography.title)
            .foregroundStyle(ThemeColors.text)
          if toast.replySessionIdentifier != nil {
            Image(systemName: ThemeSymbols.reply)
              .font(ThemeTypography.caption)
              .foregroundStyle(ThemeColors.textSecondary)
          }
        }
        Text(verbatim: Self.line(of: toast))
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
    case .alert(_, let tile, let title, let detail):
      AlertToastView(name: tile.displayName, title: title, detail: detail)
    }
  }

  static func spoken(of toast: Toast) -> String {
    let line = line(of: toast)
    return line.isEmpty
      ? title(of: toast) : SpokenAnnouncement.sentence(title(of: toast), line)
  }

  static func title(of toast: Toast) -> String {
    switch toast.content {
    case .session(let agent, let badge, _, _, _, let workedSeconds):
      switch (badge, workedSeconds) {
      case (.needsYou, _): String(localized: "\(agent.displayName) needs you")
      case (.failed, _): String(localized: "\(agent.displayName) failed")
      case (.done, .some(let seconds)):
        String(localized: "\(agent.displayName) is done · \(worked(seconds))")
      case (.done, .none): String(localized: "\(agent.displayName) is done")
      }
    case .alert(_, let tile, let title, _):
      String(localized: "\(tile.displayName), a plugin: \(title)")
    case .limit(let agent, let limit):
      String(
        localized:
          "\(agent.displayName) used \(Int(limit.usedPercent))% of its \(PlanLimitPhrases.window(of: limit)) limit"
      )
    case .automation:
      String(localized: "Allow Blossom to control the terminal")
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
    switch toast.content {
    case .session(_, let badge, let line, let stage, let isRun, _):
      if let stage {
        return String(localized: "Stopped at \(stage)")
      }
      if let line {
        return line
      }
      return switch badge {
      case .needsYou: String(localized: "It is waiting for you")
      case .failed: String(localized: "It stopped on an error")
      case .done:
        isRun ? String(localized: "The run finished") : String(localized: "It is your turn")
      }
    case .alert(_, _, _, let detail):
      return detail ?? ""
    case .limit(_, let limit):
      return String(localized: "It resets in \(PlanLimitPhrases.reset(of: limit))")
    case .automation:
      return String(
        localized: "System Settings › Privacy & Security › Automation")
    }
  }
}
