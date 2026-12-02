import Bridge
import Foundation
import Presentation

@MainActor
enum SelfTest {
  static func run() -> Int32 {
    var lines = selfTest(applicationPath: Bundle.main.bundleURL.path).map { line(for: $0) }
    do {
      _ = try LogoCatalog(contentsOf: Composition.catalogLocation)
    } catch {
      lines.append(
        String(localized: "The catalog of logos could not be read: \(error.localizedDescription)"))
    }
    guard lines.isEmpty else {
      FileHandle.standardError.write(Data(lines.map { $0 + "\n" }.joined().utf8))
      return EXIT_FAILURE
    }
    print(String(localized: "Self test passed."))
    return EXIT_SUCCESS
  }

  private static func line(for failure: SelfTestFailure) -> String {
    switch failure {
    case .folder:
      String(localized: "The temporary folder of the self test could not be made.")
    case .core(let reason):
      String(localized: "The core did not start: \(reason)")
    case .engine:
      String(localized: "The JavaScript engine is not the one Blossom pins.")
    case .keys:
      String(localized: "A key of the catalog is not one Blossom can trust.")
    case .runtime:
      String(localized: "The runtime in Contents/Helpers is not the Bun that Blossom pins.")
    case .package(let identifier):
      String(
        localized:
          "The package of the adapter \(identifier) is missing or does not match its manifest."
      )
    }
  }
}
