import Bridge
import Observation

@MainActor
@Observable
public final class SettingsModel {
  let version: String
  var section = SettingsSection.general
  private(set) var preferences: Preferences?
  private(set) var isRecordingShortcut = false
  private(set) var wasShortcutRefused = false
  private(set) var adapters: [Adapter] = []
  private(set) var availableAdapters: [AvailableAdapter] = []
  private(set) var repositories = RepositoryListing.closed
  private(set) var hasUnsavedConfiguration = false
  private(set) var isLoginItemRefused = false
  private(set) var isAddingAdapter = false
  var adapterCommandLine = ""
  private(set) var wasShortcutTaken = false
  private(set) var plugins: [Plugin] = []
  private(set) var pluginGrants: [PluginGrant] = []
  private(set) var pluginRejection: PluginRejection?
  private(set) var pluginRefusedFolder: PluginRefusedFolder?
  private(set) var pluginRefusedSetting: PluginRefusedSetting?
  private(set) var pluginUnkeptCredential: PluginUnkeptCredential?
  private(set) var catalog: PluginCatalog?
  private(set) var adapterCatalog: AdapterCatalog?
  private(set) var diagnostic = ""
  private(set) var hasCopiedDiagnostic = false
  private(set) var updates: Updates?
  private var switchedPermissions: [String: Bool] = [:]
  private let send: (Intent) -> Void
  private let record: (Bool) -> Void
  private let revealConfiguration: () -> Void
  private let pickPlugin: @MainActor (@escaping @MainActor (String) -> Void) -> Void
  private let pickFolder: @MainActor (@escaping @MainActor (String) -> Void) -> Void
  private let keepCredential: (String, String, String) -> Void
  private let copy: (String) -> Void
  private let checkUpdates: () -> Void

  public init(
    version: String,
    send: @escaping (Intent) -> Void,
    record: @escaping (Bool) -> Void,
    revealConfiguration: @escaping () -> Void,
    pickPlugin: @escaping @MainActor (@escaping @MainActor (String) -> Void) -> Void,
    keepCredential: @escaping (String, String, String) -> Void,
    pickFolder: @escaping @MainActor (@escaping @MainActor (String) -> Void) -> Void,
    copy: @escaping (String) -> Void,
    checkUpdates: @escaping () -> Void
  ) {
    self.version = version
    self.send = send
    self.record = record
    self.revealConfiguration = revealConfiguration
    self.pickPlugin = pickPlugin
    self.pickFolder = pickFolder
    self.keepCredential = keepCredential
    self.copy = copy
    self.checkUpdates = checkUpdates
  }

  public func show(_ preferences: Preferences) {
    self.preferences = preferences
  }

  public func show(
    _ adapters: [Adapter],
    available: [AvailableAdapter],
    repositories: RepositoryListing
  ) {
    if adapters != self.adapters {
      self.adapters = adapters
    }
    if available != availableAdapters {
      availableAdapters = available
    }
    if repositories != self.repositories {
      self.repositories = repositories
    }
  }

  public func showAgents(addingOne isAdding: Bool) {
    section = .agents
    isAddingAdapter = isAdding
  }

  public func showShortcuts() {
    section = .shortcuts
    if !isRecordingShortcut {
      toggleRecording()
    }
  }

  public func show(_ plugins: [Plugin], rejection: PluginRejection?) {
    switchedPermissions = switchedPermissions.filter { key, isOn in
      plugins.contains { plugin in
        plugin.permissions.contains { permission in
          Self.key(of: permission, of: plugin) == key && permission.granted.isEmpty == isOn
        }
      }
    }
    if plugins != self.plugins {
      self.plugins = plugins
    }
    if rejection != pluginRejection {
      pluginRejection = rejection
    }
  }

  public func show(grants: [PluginGrant]) {
    if grants != pluginGrants {
      pluginGrants = grants
    }
  }

  public func show(refusedFolder: PluginRefusedFolder?) {
    if refusedFolder != pluginRefusedFolder {
      pluginRefusedFolder = refusedFolder
    }
  }

  public func show(refusedSetting: PluginRefusedSetting?) {
    if refusedSetting != pluginRefusedSetting {
      pluginRefusedSetting = refusedSetting
    }
  }

  public func show(unkeptCredential: PluginUnkeptCredential?) {
    if unkeptCredential != pluginUnkeptCredential {
      pluginUnkeptCredential = unkeptCredential
    }
  }

  public func show(catalog: PluginCatalog) {
    if catalog != self.catalog {
      self.catalog = catalog
    }
  }

  public func show(adapterCatalog: AdapterCatalog) {
    if adapterCatalog != self.adapterCatalog {
      self.adapterCatalog = adapterCatalog
    }
  }

  public func show(hasUnsavedConfiguration: Bool) {
    if hasUnsavedConfiguration != self.hasUnsavedConfiguration {
      self.hasUnsavedConfiguration = hasUnsavedConfiguration
    }
  }

  public func show(diagnostic: String) {
    if diagnostic != self.diagnostic {
      self.diagnostic = diagnostic
      hasCopiedDiagnostic = false
    }
  }

  func copyDiagnostic() {
    copy(diagnostic)
    hasCopiedDiagnostic = true
  }

  public func show(updates: Updates?) {
    if updates != self.updates {
      self.updates = updates
    }
  }

  func checkForUpdates() {
    if case .allowed = updates {
      checkUpdates()
    }
  }

  public func show(isLoginItemRefused: Bool) {
    if isLoginItemRefused != self.isLoginItemRefused {
      self.isLoginItemRefused = isLoginItemRefused
    }
  }

  public func shortcutRecorded(_ shortcut: Shortcut) {
    isRecordingShortcut = false
    change(.commandShortcut(shortcut: shortcut))
  }

  public func shortcutRefused() {
    isRecordingShortcut = false
    wasShortcutRefused = true
  }

  public func shortcutTaken() {
    isRecordingShortcut = false
    wasShortcutTaken = true
  }

  public func recordingCancelled() {
    isRecordingShortcut = false
  }

  func change(_ change: PreferenceChange) {
    send(.changePreference(change: change))
  }

  func toggleRecording() {
    wasShortcutRefused = false
    wasShortcutTaken = false
    isRecordingShortcut.toggle()
    record(isRecordingShortcut)
  }

  func switchAdapter(_ adapter: Adapter, isOn: Bool) {
    send(.switchAdapter(adapterIdentifier: adapter.identifier, isOn: isOn))
  }

  func allowActing(_ agent: ActingAgent, isAllowed: Bool) {
    send(.act(intent: .allow(agentIdentifier: agent.identifier, isAllowed: isAllowed)))
  }

  func restartAdapter(_ adapter: Adapter) {
    send(.restartAdapter(adapterIdentifier: adapter.identifier))
  }

  func removeAdapter(_ adapter: Adapter) {
    send(.removeAdapter(adapterIdentifier: adapter.identifier))
  }

  func inspectAgents() {
    send(.manageConnection(intent: .inspect))
  }

  func connect(_ adapter: IncludedAdapter) {
    send(.manageConnection(intent: .connect(adapter: adapter)))
  }

  func disconnect(_ adapter: IncludedAdapter) {
    send(.manageConnection(intent: .disconnect(adapter: adapter)))
  }

  func listRepositories() {
    send(.manageConnection(intent: .listRepositories))
  }

  func watch(_ repositories: [String]) {
    send(.manageConnection(intent: .watch(repositories: repositories)))
  }

  func beginAddingAdapter() {
    isAddingAdapter = true
  }

  func cancelAddingAdapter() {
    isAddingAdapter = false
    adapterCommandLine = ""
  }

  func addAdapter() {
    send(.addAdapter(commandLine: adapterCommandLine))
    cancelAddingAdapter()
  }

  func editConfiguration() {
    revealConfiguration()
  }

  func addPlugin() {
    pickPlugin { [weak self] path in
      self?.manage(.install(path: path))
    }
  }

  func switchPlugin(_ plugin: Plugin, isOn: Bool) {
    manage(
      isOn
        ? .enable(pluginIdentifier: plugin.identifier)
        : .disable(pluginIdentifier: plugin.identifier)
    )
  }

  func removePlugin(_ plugin: Plugin) {
    manage(.remove(pluginIdentifier: plugin.identifier))
  }

  func isGranted(_ permission: PluginPermission, of plugin: Plugin) -> Bool {
    switchedPermissions[Self.key(of: permission, of: plugin)] ?? permission.isGranted
  }

  func switchPermission(_ permission: PluginPermission, of plugin: Plugin, isOn: Bool) {
    switchedPermissions[Self.key(of: permission, of: plugin)] = isOn
    manage(
      isOn
        ? .grant(pluginIdentifier: plugin.identifier, capability: permission.capability)
        : .revoke(pluginIdentifier: plugin.identifier, capability: permission.capability)
    )
  }

  func chooseFolder(_ folder: PluginFolder, of plugin: Plugin) {
    pickFolder { [weak self] path in
      self?.manage(
        .chooseFolder(pluginIdentifier: plugin.identifier, folder: folder.name, path: path))
    }
  }

  func changeSetting(_ setting: PluginSetting, of plugin: Plugin, to value: String) {
    manage(.changeSetting(pluginIdentifier: plugin.identifier, key: setting.key, value: value))
  }

  func keep(_ secret: String, for credential: PluginCredential, of plugin: Plugin) {
    keepCredential(plugin.identifier, credential.host, secret)
  }

  func forget(_ credential: PluginCredential, of plugin: Plugin) {
    manage(.forgetCredential(pluginIdentifier: plugin.identifier, host: credential.host))
  }

  func forgetFolder(_ folder: PluginFolder, of plugin: Plugin) {
    manage(.forgetFolder(pluginIdentifier: plugin.identifier, folder: folder.name))
  }

  func browseCatalog() {
    send(.manageCatalog(intent: .browse))
  }

  func add(_ entry: CatalogPlugin) {
    send(.manageCatalog(intent: .add(pluginIdentifier: entry.identifier)))
  }

  func install(_ adapter: OfferedAdapter) {
    send(.manageCatalog(intent: .install(packageIdentifier: adapter.identifier)))
  }

  private func manage(_ intent: PluginIntent) {
    send(.managePlugin(intent: intent))
  }

  private static func key(of permission: PluginPermission, of plugin: Plugin) -> String {
    "\(plugin.identifier) \(permission.capability)"
  }
}
