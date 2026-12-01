import SwiftUI

struct CodeView: View {
  let code: String
  let font: Font
  let tallest: CGFloat

  var body: some View {
    ScrollView {
      Text(verbatim: code)
        .font(font)
        .foregroundStyle(ThemeColors.text)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpacing.codeVertical)
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
    }
    .frame(maxHeight: tallest)
    .fixedSize(horizontal: false, vertical: true)
    .modifier(CodeBlock())
  }
}
