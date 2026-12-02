import Foundation

public struct ApplicationPlace {
  public let isTranslocated: Bool
  public let isOnReadOnlyVolume: Bool
  public let canWriteTheFolder: Bool

  public init(of bundle: URL) {
    var volume = statfs()
    isTranslocated = bundle.pathComponents.contains("AppTranslocation")
    isOnReadOnlyVolume =
      statfs(bundle.path, &volume) == 0 && volume.f_flags & UInt32(MNT_RDONLY) != 0
    canWriteTheFolder = FileManager.default.isWritableFile(
      atPath: bundle.deletingLastPathComponent().path)
  }
}
