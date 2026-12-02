import Bridge
import Foundation

@MainActor
enum PlanLimitPhrases {
  private static let minutesInAWeek: UInt32 = 10_080
  private static let minutesInADay: UInt32 = 1_440
  private static let minutesInAnHour: UInt32 = 60
  private static let secondsInADay: UInt64 = 86_400
  private static let daysSaidAsDays: UInt64 = 2

  static func window(of limit: PlanLimit) -> String {
    let minutes = limit.windowMinutes
    if minutes % minutesInAWeek == 0 {
      let weeks = Int(minutes / minutesInAWeek)
      return weeks == 1 ? String(localized: "week") : String(localized: "\(weeks) weeks")
    }
    if minutes % minutesInADay == 0 {
      let days = Int(minutes / minutesInADay)
      return days == 1 ? String(localized: "day") : String(localized: "\(days) d")
    }
    if minutes % minutesInAnHour == 0 {
      return String(localized: "\(Int(minutes / minutesInAnHour)) h")
    }
    return String(localized: "\(Int(minutes)) min")
  }

  static func share(of limit: PlanLimit) -> String {
    String(localized: "\(window(of: limit)) \(Int(limit.usedPercent))%")
  }

  static func reset(of limit: PlanLimit, at now: Date = Date()) -> String {
    let current = UInt64(max(now.timeIntervalSince1970, 0))
    let left = limit.resetsAtSeconds > current ? limit.resetsAtSeconds - current : 0
    if left >= secondsInADay * daysSaidAsDays {
      return String(localized: "\(Int(left / secondsInADay)) days")
    }
    return ToastMessageView.worked(left)
  }

  static func spoken(of limits: [PlanLimit]) -> String {
    limits
      .map { limit in
        String(
          localized:
            "\(window(of: limit)) limit, \(Int(limit.usedPercent)) percent used, resets in \(reset(of: limit))"
        )
      }
      .reduce(String(localized: "Plan limits")) { spoken, limit in
        SpokenAnnouncement.sentence(spoken, limit)
      }
  }
}
