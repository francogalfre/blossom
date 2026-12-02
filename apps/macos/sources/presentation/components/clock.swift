import SwiftUI

struct ClockSchedule: TimelineSchedule {
  let beginning: Date
  let interval: TimeInterval
  let isPaused: Bool

  func entries(from startDate: Date, mode: TimelineScheduleMode) -> UnfoldFirstSequence<Date> {
    let ticks = (max(startDate.timeIntervalSince(beginning), 0) / interval).rounded(.down)
    let first = beginning.addingTimeInterval(ticks * interval)
    let interval = interval
    let isPaused = isPaused
    return sequence(first: first) { date in
      isPaused ? nil : date.addingTimeInterval(interval)
    }
  }
}
