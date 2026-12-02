import Foundation
import SwiftUI
import Testing

@testable import Presentation

struct ClockScheduleTests {
  private let beginning = Date(timeIntervalSinceReferenceDate: 1000)

  @Test func aClockTicksOnTheSecondsOfItsBeginning() {
    let schedule = ClockSchedule(beginning: beginning, interval: 1, isPaused: false)

    let ticks = Array(
      schedule.entries(from: beginning.addingTimeInterval(75.4), mode: .normal).prefix(3))

    #expect(
      ticks == [75, 76, 77].map { beginning.addingTimeInterval($0) })
  }

  @Test func aPausedClockDrawsOnceAndWaits() {
    let schedule = ClockSchedule(beginning: beginning, interval: 1, isPaused: true)

    let ticks = Array(schedule.entries(from: beginning.addingTimeInterval(75.4), mode: .normal))

    #expect(ticks == [beginning.addingTimeInterval(75)])
  }
}
