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
    let files = PluginPermission(capability: .files, asked: ["~/notes"], granted: ["~/notes"])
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
        capability: .network, asked: ["api.example.com"], granted: ["api.example.com"])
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
      pickPlugin: pickPlugin
    )
  }
}
