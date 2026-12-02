import Bridge
import Foundation

@MainActor
public struct Uninstaller {
  private let plan: UninstallationSummary
  private let carryOut: () -> [String]
  private let tokenCount: Int?
  private let isLoginItem: Bool
  private let application: String
  private let write: (String) -> Void
  private let read: () -> String?
  private let forgetTokens: () -> Bool
  private let leaveTheLoginItems: () -> Bool
  private let trashTheApplication: () -> Bool

  public init(
    plan: UninstallationSummary,
    carryOut: @escaping () -> [String],
    tokenCount: Int?,
    isLoginItem: Bool,
    application: String,
    write: @escaping (String) -> Void,
    read: @escaping () -> String?,
    forgetTokens: @escaping () -> Bool,
    leaveTheLoginItems: @escaping () -> Bool,
    trashTheApplication: @escaping () -> Bool
  ) {
    self.plan = plan
    self.carryOut = carryOut
    self.tokenCount = tokenCount
    self.isLoginItem = isLoginItem
    self.application = application
    self.write = write
    self.read = read
    self.forgetTokens = forgetTokens
    self.leaveTheLoginItems = leaveTheLoginItems
    self.trashTheApplication = trashTheApplication
  }

  public func run() -> Bool {
    write(description)
    write(
      String(
        localized: "Type yes and press Return to remove all of this, or anything else to keep it:"))
    guard read()?.trimmingCharacters(in: .whitespaces).lowercased() == "yes" else {
      write(String(localized: "Nothing was removed."))
      return false
    }
    var unremoved = carryOut()
    if tokenCount != 0 && !forgetTokens() {
      unremoved.append(String(localized: "The tokens of plugins in the Keychain"))
    }
    if isLoginItem && !leaveTheLoginItems() {
      unremoved.append(String(localized: "Blossom in the login items"))
    }
    if !unremoved.isEmpty || !trashTheApplication() {
      unremoved.append(application)
    }
    guard unremoved.isEmpty else {
      write(
        String(
          localized:
            "Removed, except what follows. Remove it by hand, or run this again; the app stays until the rest is gone:"
        ))
      for path in unremoved {
        write(item(path))
      }
      return false
    }
    write(String(localized: "Blossom is removed."))
    return true
  }

  private var description: String {
    var lines = [String(localized: "Blossom will remove:")]
    lines += plan.hooks.filter { !$0.isLeftAlone }.map {
      item(String(localized: "Its hooks from \($0.path), the file of \($0.tool)"))
    }
    lines += plan.removed.map { item($0) }
    if !plan.kept.contains(where: { $0.path == plan.folder }) {
      lines.append(item(String(localized: "\(plan.folder), once nothing is left in it")))
    }
    switch tokenCount {
    case .none:
      lines.append(item(String(localized: "The tokens of plugins in the Keychain")))
    case .some(let count) where count > 0:
      lines.append(item(String(localized: "Tokens of plugins in the Keychain: \(count)")))
    case .some:
      break
    }
    if isLoginItem {
      lines.append(item(String(localized: "Blossom from the login items")))
    }
    lines.append(item(String(localized: "\(application), moved to the Trash")))
    let leftAlone = plan.hooks.filter(\.isLeftAlone)
    if !plan.kept.isEmpty || !leftAlone.isEmpty {
      lines.append(String(localized: "It will keep:"))
      lines += plan.kept.map { item(kept($0)) }
      lines += leftAlone.map {
        item(
          String(
            localized:
              "\($0.path), the file of \($0.tool), as it is: Blossom cannot change it safely. Take its hooks out by hand, as the guide of its adapter says."
          ))
      }
    }
    return lines.joined(separator: "\n")
  }

  private func kept(_ entry: KeptEntry) -> String {
    switch entry.reason {
    case .backups:
      String(
        localized:
          "\(entry.path): the copies of the files of your tools from before each time Blossom wrote them. Delete it yourself, or run this again with --remove-backups."
      )
    case .shared:
      String(
        localized:
          "\(entry.path): it is shared with an installed Blossom, whose own uninstall removes it. If there is none, Disconnect each tool in this build before you run this, or delete it yourself."
      )
    case .link:
      String(
        localized:
          "\(entry.path): it is a link, so what it leads to is left alone. Remove it yourself."
      )
    }
  }

  private func item(_ text: String) -> String {
    "  - \(text)"
  }
}
