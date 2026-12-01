import CoreGraphics

struct LogoPathReader {
  private static let separators: Set<Unicode.Scalar> = [" ", "\t", "\n", "\r", "\u{C}", ","]
  private static let commands = Set("MmZzLlHhVvCcSsQqTtAa".unicodeScalars)
  private static let digits = Set("0123456789".unicodeScalars)

  private let scalars: [Unicode.Scalar]
  private var position = 0

  init(_ pathData: String) {
    scalars = Array(pathData.unicodeScalars)
  }

  var isAtEnd: Bool {
    mutating get {
      skipSeparators()
      return position == scalars.count
    }
  }

  var startsWithNumber: Bool {
    mutating get {
      skipSeparators()
      guard let scalar = peek() else { return false }
      return Self.digits.contains(scalar) || scalar == "." || scalar == "-" || scalar == "+"
    }
  }

  mutating func command() -> Character? {
    skipSeparators()
    guard let scalar = peek(), Self.commands.contains(scalar) else { return nil }
    position += 1
    return Character(scalar)
  }

  mutating func flag() -> Bool? {
    skipSeparators()
    guard let scalar = peek(), scalar == "0" || scalar == "1" else { return nil }
    position += 1
    return scalar == "1"
  }

  mutating func number() -> CGFloat? {
    skipSeparators()
    let start = position
    if let sign = peek(), sign == "-" || sign == "+" {
      position += 1
    }
    let integerDigitCount = skipDigits()
    var fractionDigitCount = 0
    if peek() == "." {
      position += 1
      fractionDigitCount = skipDigits()
    }
    guard integerDigitCount + fractionDigitCount > 0 else {
      position = start
      return nil
    }
    skipExponent()
    guard
      let value = Double(String(String.UnicodeScalarView(scalars[start..<position]))),
      value.isFinite
    else {
      position = start
      return nil
    }
    return value
  }

  private func peek() -> Unicode.Scalar? {
    position < scalars.count ? scalars[position] : nil
  }

  private mutating func skipSeparators() {
    while let scalar = peek(), Self.separators.contains(scalar) {
      position += 1
    }
  }

  private mutating func skipDigits() -> Int {
    let start = position
    while let scalar = peek(), Self.digits.contains(scalar) {
      position += 1
    }
    return position - start
  }

  private mutating func skipExponent() {
    let start = position
    guard let marker = peek(), marker == "e" || marker == "E" else { return }
    position += 1
    if let sign = peek(), sign == "-" || sign == "+" {
      position += 1
    }
    if skipDigits() == 0 {
      position = start
    }
  }
}
