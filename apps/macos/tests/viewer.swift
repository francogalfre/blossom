import Foundation
import Testing

@testable import Platform

struct FileViewerTests {
  @Test func aFileThatExistsIsTheOneShown() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "configuration.json")
    try Data().write(to: file)

    #expect(FileViewer.nearestExisting(to: file).path == file.path)
  }

  @Test func aFileThatIsMissingGivesWayToTheNearestFolderThatExists() throws {
    let folder = try temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appending(path: "Blossom/nested/configuration.json")

    #expect(FileViewer.nearestExisting(to: file).path == folder.path)
  }

  private func temporaryFolder() throws -> URL {
    let folder = FileManager.default.temporaryDirectory
      .appending(path: "blossom-viewer-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    return folder
  }
}
