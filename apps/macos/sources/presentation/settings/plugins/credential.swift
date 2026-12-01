import Bridge
import SwiftUI

struct PluginCredentialView: View {
  let model: SettingsModel
  let plugin: Plugin
  let name: String
  let credential: PluginCredential
  @State private var secret = ""

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text("Token for \(credential.host)")
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.text)
      Text("Sent only to \(credential.host) as \(header). Blossom never gives it to \(name).")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .fixedSize(horizontal: false, vertical: true)
      HStack(spacing: ThemeSpacing.adapterRowItem) {
        SecureField(text: $secret, prompt: prompt) {
          Text("Token for \(credential.host)")
        }
        .labelsHidden()
        .textFieldStyle(.plain)
        .font(ThemeTypography.code)
        .foregroundStyle(ThemeWindowColors.text)
        .padding(.horizontal, ThemeSpacing.controlEdge)
        .frame(height: ThemeSizes.control)
        .background(ThemeWindowColors.controlFill, in: shape)
        .overlay {
          shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        }
        .onSubmit(keep)
        .accessibilityLabel(Text("Token of \(name) for \(credential.host)"))
        .accessibilityValue(prompt)
        WindowButtonView(title: "Keep", isPrimary: false, action: keep)
          .disabled(secret.isEmpty)
          .accessibilityLabel(Text("Keep the token of \(name) for \(credential.host)"))
        if credential.isKept {
          WindowButtonView(title: "Delete", isPrimary: false) {
            model.forget(credential, of: plugin)
          }
          .accessibilityLabel(Text("Delete the token of \(name) for \(credential.host)"))
        }
      }
      Text("Use a token with the least access it needs.")
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .fixedSize(horizontal: false, vertical: true)
      if isUnkept {
        Text(Self.unkept)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
      }
    }
    .onChange(of: isUnkept) { _, isUnkept in
      if isUnkept {
        AccessibilityNotification.Announcement(String(localized: Self.unkept)).post()
      }
    }
  }

  private static let unkept: LocalizedStringResource =
    "Not kept: a token is one word, and the Keychain must be open."

  private var prompt: Text {
    credential.isKept ? Text("A token is kept") : Text("No token kept")
  }

  private var header: String {
    switch credential.kind {
    case .bearer: "Authorization: Bearer"
    case .token: "Authorization: token"
    case .authorization: "Authorization"
    case .apiKey: "X-API-Key"
    }
  }

  private var isUnkept: Bool {
    guard let unkept = model.pluginUnkeptCredential else { return false }
    return unkept.pluginIdentifier == plugin.identifier && unkept.host == credential.host
  }

  private func keep() {
    guard !secret.isEmpty else { return }
    model.keep(secret, for: credential, of: plugin)
    secret = ""
  }
}
