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

  private func model(
    send: @escaping (Intent) -> Void = { _ in },
    record: @escaping (Bool) -> Void = { _ in }
  ) -> SettingsModel {
    SettingsModel(version: "0.1.0", send: send, record: record)
  }
}
