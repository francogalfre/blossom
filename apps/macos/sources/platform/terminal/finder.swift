import Darwin
import Foundation

public struct ProgramFinder: Sendable {
  private static let foldersOfTheMachine = [
    "/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin",
  ]
  private static let foldersOfTheUser = [".local/bin", ".cargo/bin", ".nix-profile/bin"]
  private static let programsFolder = "Contents/MacOS"
  private static let writableByOthers: mode_t = S_IWGRP | S_IWOTH
  private static let runnable: mode_t = S_IXUSR

  private let folders: [URL]

  public init(folders: [URL]) {
    self.folders = folders
  }

  public static func usual(home: URL) -> Self {
    Self(
      folders: foldersOfTheMachine.map { URL(fileURLWithPath: $0, isDirectory: true) }
        + foldersOfTheUser.map { home.appendingPathComponent($0, isDirectory: true) }
    )
  }

  func find(_ name: String, inside application: URL? = nil) -> URL? {
    guard !name.isEmpty, !name.contains("/") else { return nil }
    let bundled = application.map {
      $0.appendingPathComponent(Self.programsFolder, isDirectory: true)
    }
    return ([bundled].compactMap { $0 } + folders)
      .map { $0.appendingPathComponent(name, isDirectory: false).resolvingSymlinksInPath() }
      .first(where: Self.isTrusted)
  }

  private static func isTrusted(_ candidate: URL) -> Bool {
    var status = stat()
    guard stat(candidate.path, &status) == 0 else { return false }
    let isOwned = status.st_uid == getuid() || status.st_uid == 0
    return status.st_mode & S_IFMT == S_IFREG && isOwned
      && status.st_mode & runnable != 0 && status.st_mode & writableByOthers == 0
  }
}
