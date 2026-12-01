import SwiftUI

struct LogoOutline {
  static let box = CGRect(x: 0, y: 0, width: 24, height: 24)

  let path: Path

  init?(pathData: String) {
    var reader = LogoPathReader(pathData)
    var pen = LogoPen()
    guard var command = reader.command(), command == "M" || command == "m" else { return nil }
    while true {
      guard pen.draw(command, reading: &reader) else { return nil }
      if reader.isAtEnd {
        break
      }
      if reader.startsWithNumber {
        guard let repeated = Self.repetition(of: command) else { return nil }
        command = repeated
      } else {
        guard let next = reader.command() else { return nil }
        command = next
      }
    }
    guard !pen.path.boundingRect.intersection(Self.box).isEmpty else { return nil }
    path = pen.path
  }

  private static func repetition(of command: Character) -> Character? {
    switch command {
    case "M": "L"
    case "m": "l"
    case "Z", "z": nil
    default: command
    }
  }
}
