import Foundation
import Testing

@testable import Platform

struct ApplicationPlaceTests {
  @Test func anAppInAFolderTheUserCanChangeCanBeReplaced() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }

    let place = ApplicationPlace(of: try application(in: folder))

    #expect(!place.isTranslocated)
    #expect(!place.isOnReadOnlyVolume)
    #expect(place.canWriteTheFolder)
  }

  @Test func anAppUnderAppTranslocationIsTranslocated() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let translocated = folder.appending(
      path: "AppTranslocation/0B6C1A6E/d", directoryHint: .isDirectory)
    try FileManager.default.createDirectory(at: translocated, withIntermediateDirectories: true)

    #expect(ApplicationPlace(of: try application(in: translocated)).isTranslocated)
  }

  @Test func anAppInAFolderTheUserCannotWriteCannotBeReplaced() throws {
    let folder = try temporaryFolder()
    let bundle = try application(in: folder)
    try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: folder.path)
    defer {
      try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: folder.path)
      try? FileManager.default.removeItem(at: folder)
    }

    #expect(!ApplicationPlace(of: bundle).canWriteTheFolder)
  }

  @Test func anAppOnTheSystemVolumeIsOnAReadOnlyVolume() {
    let finder = URL(fileURLWithPath: "/System/Library/CoreServices/Finder.app")

    #expect(ApplicationPlace(of: finder).isOnReadOnlyVolume)
  }

  private func temporaryFolder() throws -> URL {
    let folder = FileManager.default.temporaryDirectory.appending(
      path: UUID().uuidString, directoryHint: .isDirectory)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    return folder
  }

  private func application(in folder: URL) throws -> URL {
    let bundle = folder.appending(path: "Blossom.app", directoryHint: .isDirectory)
    try FileManager.default.createDirectory(at: bundle, withIntermediateDirectories: true)
    return bundle
  }
}
