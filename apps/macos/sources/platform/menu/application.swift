import AppKit

public final class ApplicationMenu: NSMenu, NSMenuItemValidation {
  private let openSettings: () -> Void
  private let canQuit: () -> Bool
  private let quit: () -> Void

  public init(
    settingsTitle: String,
    quitTitle: String,
    windowTitle: String,
    closeTitle: String,
    openSettings: @escaping () -> Void,
    canQuit: @escaping () -> Bool,
    quit: @escaping () -> Void
  ) {
    self.openSettings = openSettings
    self.canQuit = canQuit
    self.quit = quit
    super.init(title: "")

    let settingsItem = NSMenuItem(
      title: settingsTitle,
      action: #selector(settingsChosen),
      keyEquivalent: ","
    )
    settingsItem.target = self
    let quitItem = NSMenuItem(
      title: quitTitle,
      action: #selector(quitChosen),
      keyEquivalent: "q"
    )
    quitItem.target = self
    let closeItem = NSMenuItem(
      title: closeTitle,
      action: #selector(NSWindow.performClose(_:)),
      keyEquivalent: "w"
    )
    addSubmenu(titled: "", holding: [settingsItem, .separator(), quitItem])
    addSubmenu(titled: windowTitle, holding: [closeItem])
  }

  @available(*, unavailable)
  required init(coder: NSCoder) {
    fatalError("init(coder:) is not supported")
  }

  public func validateMenuItem(_ menuItem: NSMenuItem) -> Bool {
    menuItem.action != #selector(quitChosen) || canQuit()
  }

  private func addSubmenu(titled title: String, holding items: [NSMenuItem]) {
    let submenu = NSMenu(title: title)
    items.forEach(submenu.addItem)
    let parent = NSMenuItem()
    parent.submenu = submenu
    addItem(parent)
  }

  @objc private func settingsChosen() {
    openSettings()
  }

  @objc private func quitChosen() {
    quit()
  }
}
