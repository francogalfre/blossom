import Bridge
import SwiftUI

struct GeneralPaneView: View {
  private static let refusedLoginItem: LocalizedStringResource =
    "macOS did not let Blossom change its login item. \"Open Blossom at login\" may not say what happens."

  let model: SettingsModel
  let preferences: Preferences

  var body: some View {
    SettingsPaneView(title: "General") {
      ViewThatFits(in: .vertical) {
        groups
        ScrollView {
          groups
        }
      }
    }
    .onChange(of: model.isLoginItemRefused) { _, isRefused in
      if isRefused {
        AccessibilityNotification.Announcement(String(localized: Self.refusedLoginItem)).post()
      }
    }
  }

  private var groups: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.paneBlock) {
      SettingsGroupView(
        caption: "Notch",
        note: model.isLoginItemRefused ? Self.refusedLoginItem : nil
      ) {
        SettingsRowView(label: "Open Blossom at login") {
          SwitchView(
            label: Text("Open Blossom at login"),
            isOn: binding(preferences.opensAtLogin) { .opensAtLogin(opensAtLogin: $0) }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Show on") {
          SegmentedView(
            label: "Show on",
            options: [(.builtIn, "Built-in display"), (.main, "Main display")],
            selection: binding(preferences.screen) { .screen(screen: $0) }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Hide in full screen apps") {
          SwitchView(
            label: Text("Hide in full screen apps"),
            isOn: binding(preferences.hidesInFullScreen) {
              .hidesInFullScreen(hidesInFullScreen: $0)
            }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Hide over apps that fill the screen") {
          SwitchView(
            label: Text("Hide over apps that fill the screen"),
            isOn: binding(preferences.countsAppsThatFillTheScreen) {
              .countsAppsThatFillTheScreen(countsAppsThatFillTheScreen: $0)
            }
          )
          .disabled(!preferences.hidesInFullScreen)
        }
        RowSeparatorView()
        SettingsRowView(label: "Hide until something needs you") {
          SwitchView(
            label: Text("Hide until something needs you"),
            isOn: binding(preferences.hidesUntilNeeded) {
              .hidesUntilNeeded(hidesUntilNeeded: $0)
            }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Show what a request would do") {
          SwitchView(
            label: Text("Show what a request would do"),
            isOn: binding(preferences.showsWhatRequestsWouldDo) {
              .showsWhatRequestsWouldDo(showsWhatRequestsWouldDo: $0)
            }
          )
        }
      }
      SettingsGroupView(caption: "Appearance") {
        AppearancePreviewView(accent: preferences.accent)
        RowSeparatorView()
        SettingsRowView(label: "Theme") {
          SegmentedView(
            label: "Theme",
            options: [(.system, "System"), (.light, "Light"), (.dark, "Dark")],
            selection: binding(preferences.scheme) { .scheme(scheme: $0) }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Accent") {
          AccentSwatchesView(
            label: "Accent",
            selection: binding(preferences.accent) { .accent(accent: $0) }
          )
        }
      }
      SettingsGroupView(caption: "Feedback") {
        SettingsRowView(label: "Play a sound when an agent") {
          HStack(spacing: ThemeSpacing.rowControlItem) {
            ToggleButtonView(
              title: "needs you",
              label: "Play a sound when an agent needs you",
              isOn: binding(preferences.playsNeedsYouSound) {
                .playsNeedsYouSound(playsNeedsYouSound: $0)
              }
            )
            ToggleButtonView(
              title: "fails",
              label: "Play a sound when an agent fails",
              isOn: binding(preferences.playsFailedSound) {
                .playsFailedSound(playsFailedSound: $0)
              }
            )
            ToggleButtonView(
              title: "is done",
              label: "Play a sound when an agent is done",
              isOn: binding(preferences.playsDoneSound) {
                .playsDoneSound(playsDoneSound: $0)
              }
            )
          }
        }
        RowSeparatorView()
        SettingsRowView(label: "Done for work of at least") {
          SegmentedView(
            label: "Done for work of at least",
            options: [
              (.any, "Any"), (.halfAMinute, "30 sec"), (.oneMinute, "1 min"),
              (.twoMinutes, "2 min"), (.fiveMinutes, "5 min"),
            ],
            selection: binding(preferences.doneThreshold) { .doneThreshold(doneThreshold: $0) }
          )
        }
        RowSeparatorView()
        SettingsRowView(label: "Trackpad tap on alerts, peek and approvals") {
          SwitchView(
            label: Text("Trackpad tap on alerts, peek and approvals"),
            isOn: binding(preferences.playsHaptics) { .playsHaptics(playsHaptics: $0) }
          )
        }
      }
    }
  }

  private func binding<Value>(
    _ value: Value,
    _ change: @escaping (Value) -> PreferenceChange
  ) -> Binding<Value> {
    Binding(
      get: { value },
      set: { model.change(change($0)) }
    )
  }
}
