import Bridge
import SwiftUI

struct PluginPermissionView: View {
  let model: SettingsModel
  let plugin: Plugin
  let name: String
  let permission: PluginPermission

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        title
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.text)
        if permission.capability == .alerts {
          Text(
            "Lets it wake at a time it sets and show a short message as a toast, at most 6 an hour."
          )
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
        }
        ForEach(permission.asked, id: \.self) { entry in
          HStack(spacing: ThemeSpacing.keycapMeaning) {
            Text(verbatim: entry)
              .font(ThemeTypography.code)
              .foregroundStyle(ThemeWindowColors.textSecondary)
              .fixedSize(horizontal: false, vertical: true)
            if isGranted, !permission.granted.contains(entry) {
              Text("not granted yet")
                .font(ThemeTypography.caption)
                .foregroundStyle(ThemeWindowColors.textTertiary)
                .fixedSize()
            }
          }
          if permission.sends.contains(entry) {
            HStack(spacing: ThemeSpacing.keycapMeaning) {
              Text("Sends data to \(entry)")
                .font(ThemeTypography.caption)
                .foregroundStyle(ThemeWindowColors.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
              if isGranted, !permission.grantedSends.contains(entry) {
                Text("not granted yet")
                  .font(ThemeTypography.caption)
                  .foregroundStyle(ThemeWindowColors.textTertiary)
                  .fixedSize()
              }
            }
          }
        }
      }
      .accessibilityElement(children: .combine)
      Spacer(minLength: 0)
      SwitchView(
        label: Text("\(capability) for \(name)"),
        isOn: Binding(
          get: { isGranted },
          set: { model.switchPermission(permission, of: plugin, isOn: $0) }
        )
      )
      .accessibilityHint(Text(verbatim: hint))
    }
  }

  private var hint: String {
    guard permission.capability != .alerts else {
      return String(
        localized:
          "Lets it wake at a time it sets and show a short message as a toast, at most 6 an hour.")
    }
    return permission.asked.map { entry in
      permission.sends.contains(entry)
        ? String(localized: "\(entry), sends data to it") : entry
    }
    .joined(separator: "\n")
  }

  private var isGranted: Bool {
    model.isGranted(permission, of: plugin)
  }

  private var title: Text {
    switch permission.capability {
    case .network: Text("Network, to these hosts")
    case .files: Text("Files, to read these paths")
    case .sendingWithCredential: Text("Send data with its token to these hosts")
    case .alerts: Text("Alerts")
    }
  }

  private var capability: String {
    switch permission.capability {
    case .network: String(localized: "Network")
    case .files: String(localized: "Files")
    case .sendingWithCredential: String(localized: "Sending with its token")
    case .alerts: String(localized: "Alerts")
    }
  }
}
