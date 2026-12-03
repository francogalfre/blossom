import SwiftUI

struct RequestCommandView: View {
  let text: String
  let scrollsWithKeys: Bool

  var body: some View {
    let lines = text.components(separatedBy: "\n")

    ContentScrollView(
      rowCount: lines.count,
      label: String(localized: "The command"),
      scrollsWithKeys: scrollsWithKeys
    ) { index in
      Text(verbatim: lines[index].isEmpty ? " " : lines[index])
        .font(ThemeTypography.requestCode)
        .foregroundStyle(ThemeColors.text)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
    }
  }
}
