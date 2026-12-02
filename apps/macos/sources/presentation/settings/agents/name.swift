import Bridge
import SwiftUI

struct AdapterNameView: View {
  let name: String
  let origin: AdapterOrigin
  let commandLine: String
  var isDimmed = false

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text(verbatim: name)
        .font(ThemeTypography.rowTitle)
        .foregroundStyle(isDimmed ? ThemeWindowColors.textSecondary : ThemeWindowColors.text)
      switch origin {
      case .own:
        Text(verbatim: commandLine)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .truncationMode(.middle)
      case .included:
        Text("Included with Blossom")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
      case .package(let identifier, let version):
        if let version {
          Text("Version \(version)")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        } else {
          Text(verbatim: identifier)
            .font(ThemeTypography.code)
            .foregroundStyle(ThemeWindowColors.textTertiary)
        }
      }
    }
    .lineLimit(1)
  }
}
