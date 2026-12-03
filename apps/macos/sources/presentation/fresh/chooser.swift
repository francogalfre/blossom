@MainActor
public protocol FolderChooser: AnyObject {
  func chooseFolder(_ chosen: @escaping @MainActor (String?) -> Void)
}
