import Bridge
import SwiftUI

struct PluginSettingView: View {
  let model: SettingsModel
  let plugin: Plugin
  let name: String
  let setting: PluginSetting
  @State private var text = ""
  @FocusState private var isTyping: Bool

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text(verbatim: setting.title)
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.text)
      TextField(
        text: $text,
        prompt: Text(verbatim: setting.defaultValue)
          .foregroundStyle(ThemeWindowColors.textTertiary)
      ) {
        Text("\(setting.title) of \(name)")
      }
      .labelsHidden()
      .textFieldStyle(.plain)
      .font(ThemeTypography.code)
      .foregroundStyle(ThemeWindowColors.text)
      .padding(.horizontal, ThemeSpacing.controlEdge)
      .frame(height: ThemeSizes.control)
      .background(ThemeWindowColors.controlFill, in: shape)
      .overlay {
        if isTyping {
          shape.strokeBorder(.tint, lineWidth: ThemeSizes.focusRing)
        } else {
          shape.strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        }
      }
      .focused($isTyping)
      .onSubmit {
        model.changeSetting(setting, of: plugin, to: text)
      }
      .onChange(of: isTyping) { _, isTyping in
        if !isTyping, text != (setting.value ?? "") {
          model.changeSetting(setting, of: plugin, to: text)
        }
      }
      .accessibilityLabel(Text("\(setting.title) of \(name)"))
      .accessibilityHint(Text("Empty to use \(setting.defaultValue)"))
      if let help = setting.help {
        Text(verbatim: help)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
      if isRefused {
        Text("Not saved: one line of 256 characters at most, with no hidden characters.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textSecondary)
          .fixedSize(horizontal: false, vertical: true)
      }
    }
    .onAppear {
      text = setting.value ?? ""
    }
    .onChange(of: setting.value) { _, value in
      text = value ?? ""
    }
  }

  private var isRefused: Bool {
    guard let refused = model.pluginRefusedSetting else { return false }
    return refused.pluginIdentifier == plugin.identifier && refused.key == setting.key
  }
}
