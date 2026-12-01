import Bridge
import SwiftUI

extension SessionRow {
  private static let millisecondsInASecond: TimeInterval = 1000

  var statusBeginning: Date {
    Date(
      timeIntervalSince1970: TimeInterval(sinceEpochMilliseconds) / Self.millisecondsInASecond
    )
  }

  var displayTitle: Text {
    title.map { Text(verbatim: $0) } ?? Text("Untitled session")
  }
}
