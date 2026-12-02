import Foundation

struct Identity {
  let name: String
  let commit: String

  init(bundle: Bundle) throws {
    guard
      let name = bundle.object(forInfoDictionaryKey: "BlossomIdentity") as? String,
      !name.isEmpty
    else { throw IdentityMissing() }
    self.name = name
    self.commit = bundle.object(forInfoDictionaryKey: "BlossomCommit") as? String ?? ""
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
