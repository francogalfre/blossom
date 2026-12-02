import Bridge
import Foundation

@MainActor
struct TimerReading {
  let clock: String
  let count: Double
  let spoken: String
  let hasEnded: Bool

  init(timer: PluginTimer, at date: Date) {
    switch timer {
    case .until(let seconds):
      let end = Self.moment(seconds)
      clock = ElapsedView.clock(from: date, to: end)
      count = max(end.timeIntervalSince(date), 0).rounded(.down)
      spoken = String(localized: "\(ElapsedView.spoken(from: date, to: end)) left")
      hasEnded = date >= end
    case .since(let seconds):
      let beginning = Self.moment(seconds)
      clock = ElapsedView.clock(from: beginning, to: date)
      count = max(date.timeIntervalSince(beginning), 0).rounded(.down)
      spoken = ElapsedView.spoken(from: beginning, to: date)
      hasEnded = false
    }
  }

  static func moment(_ seconds: UInt64) -> Date {
    Date(timeIntervalSince1970: TimeInterval(seconds))
  }
}
