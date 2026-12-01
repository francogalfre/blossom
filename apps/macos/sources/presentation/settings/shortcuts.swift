import Bridge
import SwiftUI

struct ShortcutsPaneView: View {
  private static let requestKeys: [(action: LocalizedStringKey, key: LocalizedStringKey)] = [
    ("Allow once", "A"),
    ("Always allow", "⇧A"),
    ("Reject", "D"),
    ("Always reject", "⇧D"),
    ("Next request", "Tab"),
    ("Later", "esc"),
  ]

  let model: SettingsModel
  let preferences: Preferences

  var body: some View {
    SettingsPaneView(title: "Shortcuts") {
      SettingsGroupView(
        caption: "Global",
        note: globalNote
      ) {
        SettingsRowView(label: "Open the command bar") {
          recorder
        }
      }
      SettingsGroupView(
        caption: "Requests",
        note: "These keys are fixed. They work only after you hover or click."
      ) {
        ForEach(Self.requestKeys.indices, id: \.self) { index in
          if index > 0 {
            RowSeparatorView()
          }
          SettingsRowView(label: Self.requestKeys[index].action) {
            SettingsKeycapView(key: Text(Self.requestKeys[index].key))
              .accessibilityLabel(Text(Self.requestKeys[index].action))
              .accessibilityValue(Text(Self.requestKeys[index].key))
          }
        }
      }
    }
    .onDisappear {
      if model.isRecordingShortcut {
        model.toggleRecording()
      }
    }
    .onChange(of: globalNote) { _, note in
      if let note {
        AccessibilityNotification.Announcement(String(localized: note)).post()
      }
    }
  }

  private var globalNote: LocalizedStringResource? {
    if model.wasShortcutTaken {
      return "Another app uses that shortcut. Record another one."
    }
    if model.wasShortcutRefused {
      return "macOS already uses that shortcut. Record another one."
    }
    return nil
  }

  private var recorder: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    let shortcut = preferences.commandShortcut
    let modifiers = modifiers(of: shortcut)

    return Button {
      model.toggleRecording()
    } label: {
      HStack(spacing: ThemeSpacing.keycapItem) {
        if model.isRecordingShortcut {
          Text("Type a shortcut")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        } else {
          ForEach(modifiers, id: \.self) { modifier in
            SettingsKeycapView(key: Text(LocalizedStringKey(modifier)))
          }
          SettingsKeycapView(key: Text(verbatim: shortcut.key))
        }
      }
      .frame(height: ThemeSizes.control)
      .contentShape(shape)
      .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .accessibilityLabel("Open the command bar")
    .accessibilityValue(
      model.isRecordingShortcut
        ? Text("Type a shortcut") : Text(verbatim: modifiers.joined() + shortcut.key)
    )
    .accessibilityHint("Records a new shortcut")
  }

  private func modifiers(of shortcut: Shortcut) -> [String] {
    let modifiers = [
      (shortcut.holdsControl, "⌃"),
      (shortcut.holdsOption, "⌥"),
      (shortcut.holdsShift, "⇧"),
      (shortcut.holdsCommand, "⌘"),
    ]
    return modifiers.filter(\.0).map(\.1)
  }
}
