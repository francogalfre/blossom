import SwiftUI

public struct SettingsView: View {
  private let model: SettingsModel

  public init(model: SettingsModel) {
    self.model = model
  }

  public var body: some View {
    ZStack {
      if let preferences = model.preferences {
        HStack(spacing: 0) {
          SettingsSidebarView(model: model)
          switch model.section {
          case .general: GeneralPaneView(model: model, preferences: preferences)
          case .agents: AgentsPaneView(model: model)
          case .plugins: PluginsPaneView(model: model)
          case .shortcuts: ShortcutsPaneView(model: model, preferences: preferences)
          case .about: AboutPaneView(model: model, preferences: preferences)
          }
        }
        .tint(ThemeAccents.color(of: preferences.accent))
      }
    }
    .frame(width: ThemeSizes.settingsWindow.width, height: ThemeSizes.settingsWindow.height)
    .background(ThemeWindowColors.window)
    .ignoresSafeArea()
  }
}
