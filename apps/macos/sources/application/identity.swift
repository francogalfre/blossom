import Foundation

struct Identity {
  let name: String

  init(bundle: Bundle) throws {
    guard
      let name = bundle.object(forInfoDictionaryKey: "BlossomIdentity") as? String,
      !name.isEmpty
    else { throw IdentityMissing() }
    self.name = name
  }

  var dataFolder: URL {
    URL.applicationSupportDirectory.appending(path: name, directoryHint: .isDirectory)
  }

  var credentialService: String {
    "\(name) plugin credential"
  }
}

struct IdentityMissing: LocalizedError {
  var errorDescription: String? {
    String(localized: "This build of Blossom does not say which identity it has.")
  }
}
