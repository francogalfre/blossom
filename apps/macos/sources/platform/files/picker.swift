import AppKit
import UniformTypeIdentifiers

public enum FilePicker {
  @MainActor
  public static func pick(
    fileWithExtensions fileExtensions: [String],
    prompt: String,
    in window: NSWindow,
    picked: @escaping @MainActor (String) -> Void
  ) {
    let panel = NSOpenPanel()
    panel.canChooseFiles = true
    panel.canChooseDirectories = false
    panel.allowsMultipleSelection = false
    panel.prompt = prompt
    panel.allowedContentTypes = fileExtensions.compactMap { UTType(filenameExtension: $0) }
    panel.beginSheetModal(for: window) { response in
      guard response == .OK, let file = panel.url else { return }
      picked(file.path)
    }
  }

  @MainActor
  public static func pickFolder(
    prompt: String,
    in window: NSWindow,
    picked: @escaping @MainActor (String) -> Void
  ) {
    let panel = NSOpenPanel()
    panel.canChooseFiles = false
    panel.canChooseDirectories = true
    panel.canCreateDirectories = false
    panel.allowsMultipleSelection = false
    panel.prompt = prompt
    panel.directoryURL = FileManager.default.homeDirectoryForCurrentUser
    panel.beginSheetModal(for: window) { response in
      guard response == .OK, let folder = panel.url else { return }
      picked(folder.path)
    }
  }
}
