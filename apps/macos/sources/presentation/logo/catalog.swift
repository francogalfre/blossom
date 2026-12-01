import SwiftUI

public struct LogoCatalog: Sendable {
  private let shapes: [String: String]

  public init(contentsOf location: URL) throws {
    shapes = try JSONDecoder().decode([String: String].self, from: Data(contentsOf: location))
  }

  init() {
    shapes = [:]
  }

  func pathData(named name: String) -> String? {
    shapes[name]
  }
}

extension EnvironmentValues {
  @Entry public var logoCatalog = LogoCatalog()
}
