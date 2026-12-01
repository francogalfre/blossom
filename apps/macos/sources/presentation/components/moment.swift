import Bridge
import SwiftUI

extension Date {
  private static let millisecondsInASecond: TimeInterval = 1000

  init(epochMilliseconds: UInt64) {
    self.init(timeIntervalSince1970: TimeInterval(epochMilliseconds) / Self.millisecondsInASecond)
  }
}

extension SessionRow {
  var statusBeginning: Date {
    Date(epochMilliseconds: sinceEpochMilliseconds)
  }

  var displayTitle: Text {
    title.map { Text(verbatim: $0) } ?? Text("Untitled session")
  }
}

extension Step {
  var beganAt: Date? {
    beganAtEpochMilliseconds.map(Date.init(epochMilliseconds:))
  }

  var endedAt: Date? {
    endedAtEpochMilliseconds.map(Date.init(epochMilliseconds:))
  }
}
