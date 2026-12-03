import Bridge
import Foundation
import Testing

@testable import Presentation

@MainActor
struct PluginsPaneTests {
  @Test func theListAndTheRejectionAreTheOnesTheCoreSaidLast() {
    let model = model()
    let rejection = PluginRejection(fileName: "notes.txt", failure: .tooLarge)

    model.show([plugin("tally", isEnabled: false)], rejection: rejection)
    model.show([plugin("tally", isEnabled: true)], rejection: nil)

    #expect(model.plugins == [plugin("tally", isEnabled: true)])
    #expect(model.pluginRejection == nil)
  }

  @Test func switchesAndRemovalsAreSentAndChangeNothingByThemselves() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let probe = plugin("probe", isEnabled: false)
    let network = PluginPermission(capability: .network, asked: ["api.example.com"], granted: [])
    let files = PluginPermission(
      capability: .files, asked: ["~/notes"], granted: ["~/notes"], isGranted: true)
    model.show([probe], rejection: nil)

    model.switchPlugin(probe, isOn: true)
    model.switchPlugin(probe, isOn: false)
    model.switchPermission(network, of: probe, isOn: true)
    model.switchPermission(files, of: probe, isOn: false)
    model.removePlugin(probe)

    #expect(
      sent == [
        .managePlugin(intent: .enable(pluginIdentifier: "probe")),
        .managePlugin(intent: .disable(pluginIdentifier: "probe")),
        .managePlugin(intent: .grant(pluginIdentifier: "probe", capability: .network)),
        .managePlugin(intent: .revoke(pluginIdentifier: "probe", capability: .files)),
        .managePlugin(intent: .remove(pluginIdentifier: "probe")),
      ]
    )
    #expect(model.plugins == [probe])
  }

  @Test func aSecondPressBeforeTheCoreAnswersUndoesTheFirst() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let network = PluginPermission(capability: .network, asked: ["api.example.com"], granted: [])
    let probe = Plugin(
      identifier: "probe",
      isEnabled: false,
      status: .loading,
      indicator: nil,
      unavailability: nil,
      permissions: [network]
    )
    model.show([probe], rejection: nil)

    model.switchPermission(network, of: probe, isOn: !model.isGranted(network, of: probe))
    #expect(model.isGranted(network, of: probe))
    model.show([probe], rejection: nil)
    model.switchPermission(network, of: probe, isOn: !model.isGranted(network, of: probe))

    #expect(
      sent == [
        .managePlugin(intent: .grant(pluginIdentifier: "probe", capability: .network)),
        .managePlugin(intent: .revoke(pluginIdentifier: "probe", capability: .network)),
      ]
    )
    #expect(!model.isGranted(network, of: probe))

    var granted = probe
    granted.permissions = [
      PluginPermission(
        capability: .network, asked: ["api.example.com"], granted: ["api.example.com"],
        isGranted: true)
    ]
    model.show([granted], rejection: nil)
    #expect(!model.isGranted(network, of: granted))
    model.show([probe], rejection: nil)
    #expect(!model.isGranted(network, of: probe))
  }

  @Test func addingSendsTheFileOnlyOnceOneIsPicked() {
    var sent: [Intent] = []
    var pick: (@MainActor (String) -> Void)?
    let model = model(send: { sent.append($0) }, pickPlugin: { pick = $0 })

    model.addPlugin()
    #expect(sent.isEmpty)
    pick?("/Users/someone/Downloads/Tally.wasm")

    #expect(sent == [.managePlugin(intent: .install(path: "/Users/someone/Downloads/Tally.wasm"))])
  }

  @Test func choosingAFolderSendsWhatThePanelPickedAndForgettingSendsTheName() {
    var sent: [Intent] = []
    var picking: (@MainActor (String) -> Void)?
    let model = SettingsModel(
      version: "0.1.0",
      send: { sent.append($0) },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { picking = $0 },
      copy: { _ in },
      checkUpdates: {}
    )
    let repository = PluginFolder(name: "repository", title: "Repository", chosen: nil)
    var branch = plugin("branch", isEnabled: true)
    branch.folders = [repository]
    model.show([branch], rejection: nil)

    model.chooseFolder(repository, of: branch)
    #expect(sent.isEmpty)
    picking?("/Users/someone/code/blossom")
    model.forgetFolder(repository, of: branch)

    #expect(
      sent == [
        .managePlugin(
          intent: .chooseFolder(
            pluginIdentifier: "branch", folder: "repository", path: "/Users/someone/code/blossom")),
        .managePlugin(intent: .forgetFolder(pluginIdentifier: "branch", folder: "repository")),
      ]
    )
    #expect(model.plugins == [branch])

    let refused = PluginRefusedFolder(
      pluginIdentifier: "branch", folder: "repository", refusal: .wholeHome)
    model.show(refusedFolder: refused)
    #expect(model.pluginRefusedFolder == refused)
    model.show(refusedFolder: nil)
    #expect(model.pluginRefusedFolder == nil)
  }

  @Test func aSettingIsSentAsTypedAndTheCoreSaysWhetherItWasKept() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let repositories = PluginSetting(
      key: "repositories", title: "Repositories", help: nil,
      defaultValue: "anthropics/claude-code", value: nil)
    var releases = plugin("releases", isEnabled: true)
    releases.settings = [repositories]
    model.show([releases], rejection: nil)

    model.changeSetting(repositories, of: releases, to: "openai/codex")

    #expect(
      sent == [
        .managePlugin(
          intent: .changeSetting(
            pluginIdentifier: "releases", key: "repositories", value: "openai/codex"))
      ]
    )
    let refused = PluginRefusedSetting(pluginIdentifier: "releases", key: "repositories")
    model.show(refusedSetting: refused)
    #expect(model.pluginRefusedSetting == refused)
    model.show(refusedSetting: nil)
    #expect(model.pluginRefusedSetting == nil)
  }

  @Test func aTokenGoesToTheCoreAsTypedAndDeletingItIsAnIntent() {
    var sent: [Intent] = []
    var kept: [[String]] = []
    let model = SettingsModel(
      version: "0.1.0",
      send: { sent.append($0) },
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: { _ in },
      keepCredential: { kept.append([$0, $1, $2]) },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
    let credential = PluginCredential(host: "api.linear.app", kind: .authorization, isKept: true)
    var linear = plugin("linear", isEnabled: true)
    linear.credentials = [credential]
    model.show([linear], rejection: nil)

    model.keep("lin_api_token", for: credential, of: linear)
    model.forget(credential, of: linear)

    #expect(kept == [["linear", "api.linear.app", "lin_api_token"]])
    #expect(
      sent == [
        .managePlugin(intent: .forgetCredential(pluginIdentifier: "linear", host: "api.linear.app"))
      ]
    )
    let unkept = PluginUnkeptCredential(pluginIdentifier: "linear", host: "api.linear.app")
    model.show(unkeptCredential: unkept)
    #expect(model.pluginUnkeptCredential == unkept)
  }

  @Test func browsingAndAddingFromTheCatalogAreSentAndTheCatalogIsTheOneTheCoreSaidLast() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let status = CatalogPlugin(
      identifier: "status",
      tile: PluginTile(displayName: "Status", initials: "S", logo: nil),
      version: "0.1.0",
      description: "Whether the services work.",
      network: ["www.githubstatus.com"],
      sends: [],
      tokens: [],
      sendsWithToken: [],
      files: [],
      folders: [],
      settings: [],
      hidden: [],
      asksForAlerts: false,
      hasIndicator: true,
      commands: [],
      hasPanel: false,
      hasPassed: true,
      size: 2048,
      readme: "https://github.com/galfrevn/blossom/blob/main/plugins/status/README.md",
      standing: .available
    )
    let listed = PluginCatalog(status: .listed, entries: [status], failure: nil, adding: nil)

    model.show(catalog: PluginCatalog(status: .reading, entries: [], failure: nil, adding: nil))
    model.show(catalog: listed)
    model.browseCatalog()
    model.add(status)

    #expect(model.catalog == listed)
    #expect(
      sent == [
        .manageCatalog(intent: .browse),
        .manageCatalog(intent: .add(pluginIdentifier: "status")),
      ]
    )
  }

  private func plugin(_ identifier: String, isEnabled: Bool) -> Plugin {
    Plugin(
      identifier: identifier,
      isEnabled: isEnabled,
      status: .loading,
      indicator: nil,
      unavailability: nil,
      permissions: []
    )
  }

  private func model(
    send: @escaping (Intent) -> Void = { _ in },
    pickPlugin: @escaping @MainActor (@escaping @MainActor (String) -> Void) -> Void = { _ in }
  ) -> SettingsModel {
    SettingsModel(
      version: "0.1.0",
      send: send,
      record: { _ in },
      revealConfiguration: {},
      pickPlugin: pickPlugin,
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: { _ in },
      checkUpdates: {}
    )
  }
}
