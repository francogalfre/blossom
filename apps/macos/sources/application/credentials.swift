import Bridge
import Platform

final class KeychainCredentials: CredentialKeeper {
  func read(account: String) -> String? {
    Keychain.read(account: account)
  }

  func write(account: String, secret: String) -> Bool {
    Keychain.write(account: account, secret: secret)
  }

  func delete(account: String) {
    Keychain.delete(account: account)
  }
}
