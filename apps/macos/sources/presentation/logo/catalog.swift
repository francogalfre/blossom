import Bridge
import SwiftUI

public struct LogoCatalog: Sendable {
  private let shapes: [String: String]
  private let outlines = LogoOutlines()

  public init(contentsOf location: URL) throws {
    shapes = try JSONDecoder().decode([String: String].self, from: Data(contentsOf: location))
  }

  init() {
    shapes = [:]
  }

  func pathData(named name: String) -> String? {
    shapes[name]
  }

  @MainActor
  func outline(of logo: Logo) -> LogoOutline? {
    switch logo {
    case .path(let data): outlines.outline(of: data)
    case .catalog(let name): pathData(named: name).flatMap(outlines.outline(of:))
    }
  }
}

extension EnvironmentValues {
  @Entry public var logoCatalog = LogoCatalog()
}
