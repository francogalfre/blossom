import Platform
import Presentation

final class FolderPanel: FolderChooser {
  func chooseFolder(_ chosen: @escaping @MainActor (String?) -> Void) {
    FilePicker.chooseFolder(prompt: String(localized: "Choose"), chosen: chosen)
  }
}
