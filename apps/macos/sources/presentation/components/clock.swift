import SwiftUI

struct ClockSchedule: TimelineSchedule {
  let beginning: Date
  let interval: TimeInterval
  let isPaused: Bool
  var ending: Date?

  func entries(from startDate: Date, mode: TimelineScheduleMode) -> UnfoldFirstSequence<Date> {
    let ticks = (max(startDate.timeIntervalSince(beginning), 0) / interval).rounded(.down)
    let first = beginning.addingTimeInterval(ticks * interval)
    let interval = interval
    let isPaused = isPaused
    let ending = ending
    return sequence(first: first) { date in
      let hasEnded = ending.map { date >= $0 } ?? false
      return isPaused || hasEnded ? nil : date.addingTimeInterval(interval)
    }
  }
}
