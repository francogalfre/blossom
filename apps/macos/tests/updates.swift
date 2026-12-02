import Bridge
import Foundation
import Testing

@testable import Presentation

@MainActor
struct AdapterCatalogTests {
  @Test func installingAndUpdatingSendTheIdentifierOfThePackageAndChangeNothingByThemselves() {
    var sent: [Intent] = []
    let model = SettingsModel(
      version: "0.1.0",
      send: { sent.append($0) },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
    let catalog = AdapterCatalog(
      installed: [],
      available: [Self.offered],
      installing: nil,
      failure: nil
    )
    model.show(adapterCatalog: catalog)

    model.install(Self.offered)
    model.browseCatalog()

    #expect(
      sent == [
        .manageCatalog(intent: .install(packageIdentifier: "gemini")),
        .manageCatalog(intent: .browse),
      ]
    )
    #expect(model.adapterCatalog == catalog)
  }

  private static let offered = OfferedAdapter(
    identifier: "gemini",
    displayName: "Gemini CLI",
    description: "Shows the sessions of Gemini CLI.",
    tool: "Gemini CLI",
    version: "0.1.0",
    hooks: ["~/.gemini/settings.json"],
    size: 90_112,
    hasPassed: true,
    readme: "https://github.com/galfrevn/blossom/blob/main/adapters/gemini/README.md",
    canBeInstalled: true
  )
}
