import Bridge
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

  @Test func aClockWithAnEndingStopsOnIt() {
    let ending = beginning.addingTimeInterval(77)
    let schedule = ClockSchedule(beginning: beginning, interval: 1, isPaused: false, ending: ending)

    let ticks = Array(schedule.entries(from: beginning.addingTimeInterval(75.4), mode: .normal))

    #expect(ticks == [75, 76, 77].map { beginning.addingTimeInterval($0) })
  }

  @Test @MainActor func aTimerCountsDownToItsMomentAndUpFromIt() {
    let moment = Date(timeIntervalSince1970: 1_764_583_200)
    let until = PluginTimer.until(seconds: 1_764_583_200)
    let since = PluginTimer.since(seconds: 1_764_583_200)

    let left = TimerReading(timer: until, at: moment.addingTimeInterval(-1122))
    let over = TimerReading(timer: until, at: moment.addingTimeInterval(5))
    let gone = TimerReading(timer: since, at: moment.addingTimeInterval(250))

    #expect(left.clock == "18:42")
    #expect(left.count == 1122)
    #expect(!left.hasEnded)
    #expect(over.clock == "0:00")
    #expect(over.hasEnded)
    #expect(gone.clock == "4:10")
    #expect(!gone.hasEnded)
  }
}
