import Bridge
import SwiftUI

struct PluginFolderView: View {
  let model: SettingsModel
  let plugin: Plugin
  let name: String
  let folder: PluginFolder

  var body: some View {
    HStack(spacing: ThemeSpacing.adapterRowItem) {
      VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
        Text(verbatim: folder.title)
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeWindowColors.text)
        if let chosen = folder.chosen {
          Text(verbatim: chosen)
            .font(ThemeTypography.code)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .lineLimit(1)
            .truncationMode(.middle)
        } else {
          Text("No folder chosen")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        }
        Text("Choosing a folder lets \(name) read everything in it.")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
        if let refusal {
          refusal
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
      }
      .accessibilityElement(children: .combine)
      Spacer(minLength: 0)
      if folder.chosen != nil {
        WindowButtonView(title: "Forget", isPrimary: false) {
          model.forgetFolder(folder, of: plugin)
        }
        .accessibilityLabel("Forget the folder \(folder.title) of \(name)")
      }
      WindowButtonView(title: "Choose…", isPrimary: false) {
        model.chooseFolder(folder, of: plugin)
      }
      .accessibilityLabel("Choose the folder \(folder.title) for \(name)")
      .accessibilityHint(Text("Grants \(name) reading everything in the folder you choose"))
    }
  }

  private var refusal: Text? {
    guard let refused = model.pluginRefusedFolder,
      refused.pluginIdentifier == plugin.identifier, refused.folder == folder.name
    else { return nil }
    return switch refused.refusal {
    case .wholeHome:
      Text("Choose a folder inside your home folder, not the home folder itself.")
    case .outsideHome:
      Text("Choose a folder inside your home folder.")
    case .notAFolder:
      Text("That is not a folder Blossom can read.")
    }
  }
}
