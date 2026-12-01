import Bridge
import Testing

@testable import Presentation

@MainActor
struct SettingsModelTests {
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
    playsHaptics: false
  )

  @Test func aChangeIsSentAsAnIntentAndChangesNothingByItself() {
    var sent: [Intent] = []
    let model = SettingsModel { sent.append($0) }
    model.show(preferences)

    model.change(.scheme(scheme: .dark))

    #expect(sent == [.changePreference(change: .scheme(scheme: .dark))])
    #expect(model.preferences == preferences)
  }

  @Test func thePreferencesAreTheOnesTheCoreSaidLast() {
    let model = SettingsModel { _ in }
    var changed = preferences
    changed.scheme = .dark

    model.show(preferences)
    model.show(changed)

    #expect(model.preferences == changed)
  }
}
