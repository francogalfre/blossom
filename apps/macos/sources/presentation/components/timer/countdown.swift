import Bridge
import SwiftUI

struct TimerView<Content: View>: View {
  let timer: PluginTimer
  @ViewBuilder let content: (TimerReading) -> Content
  @Environment(\.isInSight) private var isInSight

  var body: some View {
    TimelineView(schedule) { context in
      content(TimerReading(timer: timer, at: context.date))
    }
  }

  private var schedule: ClockSchedule {
    switch timer {
    case .until(let seconds):
      ClockSchedule(
        beginning: TimerReading.moment(0),
        interval: ThemeMotion.timerTick,
        isPaused: !isInSight,
        ending: TimerReading.moment(seconds)
      )
    case .since(let seconds):
      ClockSchedule(
        beginning: TimerReading.moment(seconds),
        interval: ThemeMotion.timerTick,
        isPaused: !isInSight
      )
    }
  }
}
