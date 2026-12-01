import Foundation
import Testing

@testable import Presentation

@MainActor
struct StepDurationTests {
  private let beginning = Date(timeIntervalSince1970: 1_000)

  @Test func aFinishedStepShowsHowLongItTookInMinutesAndSeconds() {
    #expect(StepRowView.duration(from: beginning, to: beginning + 42) == "0:42")
    #expect(StepRowView.duration(from: beginning, to: beginning + 0.4) == "0:00")
  }

  @Test func aDurationDropsItsFractionAsTheCountingTimeDoes() {
    #expect(StepRowView.duration(from: beginning, to: beginning + 41.9) == "0:41")
    #expect(StepRowView.duration(from: beginning, to: beginning + 3_599.6) == "59:59")
  }

  @Test func aStepOfAnHourOrMoreShowsItsHours() {
    #expect(StepRowView.duration(from: beginning, to: beginning + 3_723) == "1:02:03")
  }

  @Test func aStepThatEndedBeforeItBeganTookNoTime() {
    #expect(StepRowView.duration(from: beginning, to: beginning - 5) == "0:00")
  }
}
