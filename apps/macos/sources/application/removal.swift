import AppKit
import Bridge
import Platform
import Presentation

@MainActor
enum Removal {
  static func run(removesBackups: Bool) -> Int32 {
    guard let identity = try? Identity(bundle: .main) else {
      print(IdentityMissing().localizedDescription)
      return 1
    }
    let others = NSRunningApplication.runningApplications(
      withBundleIdentifier: Bundle.main.bundleIdentifier ?? ""
    ).filter { $0.processIdentifier != getpid() }
    guard others.isEmpty else {
      print(String(localized: "Quit \(identity.name) first, then run this again."))
      return 1
    }
    guard
      let plan = planUninstallation(
        homePath: FileManager.default.homeDirectoryForCurrentUser.path,
        folderPath: identity.dataFolder.path,
        removesBackups: removesBackups
      )
    else {
      print(
        String(
          localized: "Blossom could not tell which folder holds its data, so it removes nothing."))
      return 1
    }
    let keychain = Keychain(service: identity.credentialService)
    let application = Bundle.main.bundleURL
    let uninstaller = Uninstaller(
      plan: plan.summary(),
      carryOut: plan.carryOut,
      tokenCount: keychain.count(),
      isLoginItem: LoginItem.isHeldByTheSystem,
      application: application.path,
      write: { print($0) },
      read: { readLine() },
      forgetTokens: keychain.deleteAll,
      leaveTheLoginItems: LoginItem.leave,
      trashTheApplication: {
        (try? FileManager.default.trashItem(at: application, resultingItemURL: nil)) != nil
      }
    )
    return uninstaller.run() ? 0 : 1
  }
}
