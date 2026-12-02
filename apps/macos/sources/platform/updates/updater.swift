import Foundation
import Sparkle

@MainActor
public final class Updater {
  private let controller = SPUStandardUpdaterController(
    startingUpdater: false, updaterDelegate: nil, userDriverDelegate: nil)
  private var hasStarted = false

  public init() {}

  public static var publicKey: String {
    Bundle.main.object(forInfoDictionaryKey: "SUPublicEDKey") as? String ?? ""
  }

  public func allow(checkingAutomatically checksAutomatically: Bool) {
    if controller.updater.automaticallyChecksForUpdates != checksAutomatically {
      controller.updater.automaticallyChecksForUpdates = checksAutomatically
    }
    if !hasStarted {
      hasStarted = true
      controller.startUpdater()
    }
  }

  public func checkForUpdates() {
    controller.checkForUpdates(nil)
  }
}
