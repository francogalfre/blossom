import SwiftUI

struct CodeView: View {
  let code: String

  var body: some View {
    ScrollView {
      Text(verbatim: code)
        .font(ThemeTypography.requestCode)
        .foregroundStyle(ThemeColors.text)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpacing.codeVertical)
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
    }
    .frame(maxHeight: ThemeSizes.requestCodeLimit)
    .fixedSize(horizontal: false, vertical: true)
    .modifier(CodeBlock())
  }
}
