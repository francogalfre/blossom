import SwiftUI

struct ElapsedView: View {
  private static let second: TimeInterval = 1
  private static let secondsInAMinute: Int64 = 60
  private static let anHour = Duration.seconds(3600)
  static let widestBeforeAnHour = clock(of: anHour - .seconds(second))

  let beginning: Date
  let rollsOnlyMinutes: Bool
  @Environment(\.isInSight) private var isInSight

  var body: some View {
    TimelineView(ClockSchedule(beginning: beginning, interval: Self.second, isPaused: !isInSight)) {
      context in
      Text(verbatim: Self.clock(from: beginning, to: context.date))
        .rollingDigits(
          Self.rolled(from: beginning, to: context.date, rollsOnlyMinutes: rollsOnlyMinutes)
        )
        .accessibilityLabel(Text(verbatim: Self.spoken(from: beginning, to: context.date)))
    }
  }

  static func clock(from beginning: Date, to end: Date) -> String {
    clock(of: elapsed(from: beginning, to: end))
  }

  static func rolled(from beginning: Date, to end: Date, rollsOnlyMinutes: Bool) -> Double {
    let seconds = elapsed(from: beginning, to: end).components.seconds
    return Double(rollsOnlyMinutes ? seconds / secondsInAMinute : seconds)
  }

  static func spoken(from beginning: Date, to end: Date) -> String {
    elapsed(from: beginning, to: end)
      .formatted(.units(allowed: [.hours, .minutes, .seconds], width: .wide))
  }

  private static func clock(of elapsed: Duration) -> String {
    let pattern: Duration.TimeFormatStyle.Pattern =
      elapsed < anHour ? .minuteSecond : .hourMinuteSecond
    return elapsed.formatted(.time(pattern: pattern))
  }

  private static func elapsed(from beginning: Date, to end: Date) -> Duration {
    .seconds(Int(max(end.timeIntervalSince(beginning), 0)))
  }
}
