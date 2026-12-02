import Foundation
import LocalAuthentication
import Security

public struct Keychain: Sendable {
  private let service: String

  public init(service: String) {
    self.service = service
  }

  public func read(account: String) -> String? {
    var query = item(account: account)
    query[kSecReturnData as String] = true
    query[kSecMatchLimit as String] = kSecMatchLimitOne
    var result: CFTypeRef?
    guard SecItemCopyMatching(query as CFDictionary, &result) == errSecSuccess,
      let data = result as? Data
    else { return nil }
    return String(data: data, encoding: .utf8)
  }

  public func write(account: String, secret: String) -> Bool {
    let data = Data(secret.utf8)
    let updated = SecItemUpdate(
      item(account: account) as CFDictionary, [kSecValueData as String: data] as CFDictionary)
    guard updated == errSecItemNotFound else { return updated == errSecSuccess }
    var added = item(account: account)
    added[kSecValueData as String] = data
    added[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
    return SecItemAdd(added as CFDictionary, nil) == errSecSuccess
  }

  public func delete(account: String) {
    SecItemDelete(item(account: account) as CFDictionary)
  }

  private func item(account: String) -> [String: Any] {
    let context = LAContext()
    context.interactionNotAllowed = true
    return [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: service,
      kSecAttrAccount as String: account,
      kSecAttrSynchronizable as String: false,
      kSecUseDataProtectionKeychain as String: true,
      kSecUseAuthenticationContext as String: context,
    ]
  }
}
