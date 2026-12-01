import AppKit

public enum FileViewer {
  @MainActor
  public static func reveal(_ file: URL) {
    NSWorkspace.shared.activateFileViewerSelecting([nearestExisting(to: file)])
  }

  static func nearestExisting(to file: URL) -> URL {
    var url = file
    while !FileManager.default.fileExists(atPath: url.path), url.pathComponents.count > 1 {
      url.deleteLastPathComponent()
    }
    return url
  }
}
