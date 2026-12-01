import AppKit

public final class ApplicationMenu: NSMenu {
  private let openSettings: () -> Void

  public init(
    settingsTitle: String,
    windowTitle: String,
    closeTitle: String,
    openSettings: @escaping () -> Void
  ) {
    self.openSettings = openSettings
    super.init(title: "")

    let settings = NSMenuItem(
      title: settingsTitle,
      action: #selector(settingsChosen),
      keyEquivalent: ","
    )
    settings.target = self
    let close = NSMenuItem(
      title: closeTitle,
      action: #selector(NSWindow.performClose(_:)),
      keyEquivalent: "w"
    )
    addSubmenu(titled: "", holding: settings)
    addSubmenu(titled: windowTitle, holding: close)
  }

  @available(*, unavailable)
  required init(coder: NSCoder) {
    fatalError("init(coder:) is not supported")
  }

  private func addSubmenu(titled title: String, holding item: NSMenuItem) {
    let submenu = NSMenu(title: title)
    submenu.addItem(item)
    let parent = NSMenuItem()
    parent.submenu = submenu
    addItem(parent)
  }

  @objc private func settingsChosen() {
    openSettings()
  }
}
