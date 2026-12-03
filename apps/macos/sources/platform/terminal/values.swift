import Darwin

enum TerminalValues {
  private static let pseudoTerminalFolder = "/dev/ttys"
  private static let longestPseudoTerminalNumber = 6
  private static let longestNumber = 9
  private static let longestName = 128
  private static let longestSocket = 256
  private static let tmuxPanePrefix = "%"
  private static let itermIdentifierGroups = [8, 4, 4, 4, 12]
  private static let nameSymbols = Set("._-")
  private static let socketSymbols = Set("/._-@,+=")

  static func isPseudoTerminal(_ device: String) -> Bool {
    guard device.hasPrefix(pseudoTerminalFolder) else { return false }
    let number = device.dropFirst(pseudoTerminalFolder.count)
    return number.count <= longestPseudoTerminalNumber && isNumber(String(number))
  }

  static func isNumber(_ value: String) -> Bool {
    (1...longestNumber).contains(value.count) && value.allSatisfy { $0.isASCII && $0.isNumber }
  }

  static func isTmuxPane(_ pane: String) -> Bool {
    pane.hasPrefix(tmuxPanePrefix) && isNumber(String(pane.dropFirst(tmuxPanePrefix.count)))
  }

  static func isName(_ name: String) -> Bool {
    guard let first = name.first, first.isASCII, first.isLetter || first.isNumber,
      name.count <= longestName
    else { return false }
    return name.allSatisfy { isPlain($0) || nameSymbols.contains($0) }
  }

  static func isItermIdentifier(_ identifier: String) -> Bool {
    let groups = identifier.split(separator: "-", omittingEmptySubsequences: false)
    return groups.map(\.count) == itermIdentifierGroups
      && groups.allSatisfy { $0.allSatisfy { $0.isASCII && $0.isHexDigit } }
  }

  static func isOwnSocket(_ path: String) -> Bool {
    let isPlainPath =
      path.hasPrefix("/") && path.count <= longestSocket
      && !path.split(separator: "/").contains("..")
      && path.allSatisfy { isPlain($0) || socketSymbols.contains($0) }
    guard isPlainPath else { return false }
    var status = stat()
    guard lstat(path, &status) == 0 else { return false }
    return status.st_mode & S_IFMT == S_IFSOCK && status.st_uid == getuid()
  }

  private static func isPlain(_ character: Character) -> Bool {
    character.isASCII && (character.isLetter || character.isNumber)
  }
}
