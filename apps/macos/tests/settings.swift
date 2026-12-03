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
    countsAppsThatFillTheScreen: false,
    hidesUntilNeeded: false,
    scheme: .light,
    accent: .sky,
    playsNeedsYouSound: true,
    playsFailedSound: false,
    playsDoneSound: true,
    playsHaptics: false,
    doneThreshold: .any,
    limitThreshold: .off,
    asksCommandLinesForLimits: false,
    commandShortcut: SettingsModelTests.optionSpace,
    checksForUpdates: false,
    showsWhatRequestsWouldDo: true,
    showsWhatSessionsChanged: true,
    peekGrouping: .agent
  )

  @Test func copyingTheDiagnosticCopiesTheTextShownUntilItChanges() {
    var copied: [String] = []
    let model = model(copy: { copied.append($0) })
    model.show(diagnostic: "Blossom 0.1.0")

    model.copyDiagnostic()

    #expect(copied == ["Blossom 0.1.0"])
    #expect(model.hasCopiedDiagnostic)
    model.show(diagnostic: "Blossom 0.1.0")
    #expect(model.hasCopiedDiagnostic)
    model.show(diagnostic: "Blossom 0.1.1")
    #expect(!model.hasCopiedDiagnostic)
  }

  @Test func checkingForUpdatesAsksTheUpdaterOnlyWhenTheCoreAllowsIt() {
    var checks = 0
    let model = model(checkUpdates: { checks += 1 })

    model.checkForUpdates()
    model.show(updates: .refused(refusal: .translocated))
    model.checkForUpdates()
    model.show(updates: .allowed(checksAutomatically: false))
    model.checkForUpdates()

    #expect(checks == 1)
  }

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

  @Test func aShortcutAnotherAppHoldsSendsNothingAndSaysSoUntilTheNextRecording() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.toggleRecording()

    model.shortcutTaken()

    #expect(sent.isEmpty)
    #expect(!model.isRecordingShortcut)
    #expect(model.wasShortcutTaken)

    model.toggleRecording()

    #expect(!model.wasShortcutTaken)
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

  @Test func whatCouldNotBeSavedOrAppliedIsWhatItWasToldLast() {
    let model = model()
    #expect(!model.hasUnsavedConfiguration)
    #expect(!model.isLoginItemRefused)

    model.show(hasUnsavedConfiguration: true)
    model.show(isLoginItemRefused: true)
    #expect(model.hasUnsavedConfiguration)
    #expect(model.isLoginItemRefused)

    model.show(hasUnsavedConfiguration: false)
    model.show(isLoginItemRefused: false)
    #expect(!model.hasUnsavedConfiguration)
    #expect(!model.isLoginItemRefused)
  }

  @Test func theAdaptersAreTheOnesTheCoreSaidLast() {
    let model = model()

    model.show([adapter("1", .idle)], available: [], repositories: .closed)
    model.show([adapter("1", .off), adapter("2", .starting)], available: [], repositories: .closed)

    #expect(model.adapters == [adapter("1", .off), adapter("2", .starting)])
  }

  @Test func aSwitchARestartAndARemovalAreSentAndChangeNothingByThemselves() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    let stopped = adapter("7", .stopped(reason: .exited))
    model.show([stopped], available: [], repositories: .closed)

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

    model.beginAddingAdapter()
    #expect(model.isAddingAdapter)
    model.adapterCommandLine = "bun run 'my adapter.ts'"
    model.addAdapter()

    #expect(sent == [.addAdapter(commandLine: "bun run 'my adapter.ts'")])
    #expect(!model.isAddingAdapter)
    #expect(model.adapterCommandLine.isEmpty)
    #expect(model.adapters.isEmpty)
  }

  @Test func theListThatChangesWhileALineIsTypedLeavesTheLineAlone() {
    let model = model()
    model.beginAddingAdapter()
    model.adapterCommandLine = "bun run"

    model.show([adapter("1", .idle)], available: [], repositories: .closed)

    #expect(model.isAddingAdapter)
    #expect(model.adapterCommandLine == "bun run")
  }

  @Test func cancellingAddsNothingAndForgetsTheLine() {
    var sent: [Intent] = []
    let model = model(send: { sent.append($0) })
    model.beginAddingAdapter()
    model.adapterCommandLine = "bun"

    model.cancelAddingAdapter()

    #expect(sent.isEmpty)
    #expect(!model.isAddingAdapter)
    #expect(model.adapterCommandLine.isEmpty)
  }

  @Test func editingTheConfigurationAsksForItsFile() {
    var reveals = 0
    let model = model(revealConfiguration: { reveals += 1 })

    model.editConfiguration()

    #expect(reveals == 1)
  }

  private func adapter(_ identifier: String, _ activity: AdapterActivity) -> Adapter {
    Adapter(
      identifier: identifier,
      name: "Mock",
      commandLine: "bun run mock.ts",
      origin: .own,
      tile: nil,
      activity: activity,
      isOn: activity != .off,
      canBeRemoved: activity == .off,
      canBeDisconnected: false,
      connection: nil,
      isWorking: false
    )
  }

  private func model(
    send: @escaping (Intent) -> Void = { _ in },
    record: @escaping (Bool) -> Void = { _ in },
    revealConfiguration: @escaping () -> Void = {},
    copy: @escaping (String) -> Void = { _ in },
    checkUpdates: @escaping () -> Void = {}
  ) -> SettingsModel {
    SettingsModel(
      version: "0.1.0",
      send: send,
      record: record,
      revealConfiguration: revealConfiguration,
      pickPlugin: { _ in },
      keepCredential: { _, _, _ in },
      pickFolder: { _ in },
      copy: copy,
      checkUpdates: checkUpdates
    )
  }
}
