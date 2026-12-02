import Bridge
import Platform

final class KeychainCredentials: CredentialKeeper {
  private let keychain: Keychain

  init(keychain: Keychain) {
    self.keychain = keychain
  }

  func read(account: String) -> String? {
    keychain.read(account: account)
  }

  func write(account: String, secret: String) -> Bool {
    keychain.write(account: account, secret: secret)
  }

  func delete(account: String) {
    keychain.delete(account: account)
  }
}
