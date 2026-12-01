@MainActor
final class LogoOutlines {
  private var outlines: [String: LogoOutline?] = [:]

  nonisolated init() {}

  func outline(of pathData: String) -> LogoOutline? {
    if let outline = outlines[pathData] {
      return outline
    }
    let outline = LogoOutline(pathData: pathData)
    outlines[pathData] = outline
    return outline
  }
}
