import Bridge
import Testing

@testable import Presentation

@MainActor
struct SettingsModelTests {
  private static let optionSpace = Shortcut(
    key: "Space",
    holdsCommand: false,
    holdsControl: false,
    holdsOption: true,
    holdsShift: false
  )
  private let preferences = Preferences(
    opensAtLogin: false,
    screen: .main,
    hidesInFullScreen: true,
    hidesUntilNeeded: false,
    scheme: .light,
    accent: .sky,
    playsNeedsYouSound: true,
    playsFailedSound: false,
    playsDoneSound: true,
    playsHaptics: false,
    commandShortcut: SettingsModelTests.optionSpace,
    checksForUpdates: false
  )

  @Test func aChangeIsSentAsAnIntentAndChangesNothingByItself() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.show(preferences)

    model.change(.scheme(scheme: .dark))

    #expect(sent == [.changePreference(change: .scheme(scheme: .dark))])
    #expect(model.preferences == preferences)
  }

  @Test func thePreferencesAreTheOnesTheCoreSaidLast() {
    let model = model()
    var changed = preferences
    changed.scheme = .dark

    model.show(preferences)
    model.show(changed)

    #expect(model.preferences == changed)
  }

  @Test func aRecordedShortcutIsSentAndEndsTheRecording() {
    var sent: [Intent] = []
    var recordings: [Bool] = []
    let model = model(send: { sent.append($0) }, record: { recordings.append($0) })
    var shortcut = SettingsModelTests.optionSpace
    shortcut.key = "K"

    model.toggleRecording()
    #expect(model.isRecordingShortcut)

    model.shortcutRecorded(shortcut)

    #expect(recordings == [true])
    #expect(!model.isRecordingShortcut)
    #expect(sent == [.changePreference(change: .commandShortcut(shortcut: shortcut))])
  }

  @Test func aRefusedShortcutSendsNothingAndSaysSoUntilTheNextRecording() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.toggleRecording()

    model.shortcutRefused()

    #expect(sent.isEmpty)
    #expect(!model.isRecordingShortcut)
    #expect(model.wasShortcutRefused)

    model.toggleRecording()

    #expect(!model.wasShortcutRefused)
  }

  @Test func recordingAgainWhileRecordingStopsIt() {
    var recordings: [Bool] = []
    let model = model(record: { recordings.append($0) })

    model.toggleRecording()
    model.toggleRecording()
    model.recordingCancelled()

    #expect(recordings == [true, false])
    #expect(!model.isRecordingShortcut)
  }

  @Test func theAdaptersAreTheOnesTheCoreSaidLast() {
    let model = model()

    model.show([adapter("1", .idle)])
    model.show([adapter("1", .off), adapter("2", .starting)])

    #expect(model.adapters == [adapter("1", .off), adapter("2", .starting)])
  }

  @Test func aSwitchARestartAndARemovalAreSentAndChangeNothingByThemselves() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let stopped = adapter("7", .stopped(reason: .exited))
    model.show([stopped])

    model.switchAdapter(stopped, isOn: false)
    model.restartAdapter(stopped)
    model.removeAdapter(stopped)

    #expect(
      sent == [
        .switchAdapter(adapterIdentifier: "7", isOn: false),
        .restartAdapter(adapterIdentifier: "7"),
        .removeAdapter(adapterIdentifier: "7"),
      ]
    )
    #expect(model.adapters == [stopped])
  }

  @Test func addingSendsTheLineAsItWasTypedAndClosesTheRow() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })

    model.beginAddingAgent()
    #expect(model.isAddingAgent)
    model.agentCommandLine = "bun run 'my adapter.ts'"
    model.addAgent()

    #expect(sent == [.addAdapter(commandLine: "bun run 'my adapter.ts'")])
    #expect(!model.isAddingAgent)
    #expect(model.agentCommandLine.isEmpty)
    #expect(model.adapters.isEmpty)
  }

  @Test func cancellingAddsNothingAndForgetsTheLine() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.beginAddingAgent()
    model.agentCommandLine = "bun"

    model.cancelAddingAgent()

    #expect(sent.isEmpty)
    #expect(!model.isAddingAgent)
    #expect(model.agentCommandLine.isEmpty)
  }

  @Test func editingTheConfigurationAsksForItsFile() {
    var reveals = 0
    let model = SettingsModel(
      version: "0.1.0",
      send: { _ in },
      record: { _ in },
      revealConfiguration: { reveals += 1 }
    )

    model.editConfiguration()

    #expect(reveals == 1)
  }

  private func adapter(_ identifier: String, _ activity: AdapterActivity) -> Adapter {
    Adapter(
      identifier: identifier,
      name: "Mock",
      commandLine: "bun run mock.ts",
      tile: nil,
      activity: activity
    )
  }

  private func model(
    send: @escaping (Intent) -> Void = { _ in },
    record: @escaping (Bool) -> Void = { _ in }
  ) -> SettingsModel {
    SettingsModel(version: "0.1.0", send: send, record: record, revealConfiguration: {})
  }
}
