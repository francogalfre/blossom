import SwiftUI

struct RowSeparatorView: View {
  var body: some View {
    Rectangle()
      .fill(ThemeWindowColors.rowSeparator)
      .frame(height: ThemeSizes.hairline)
  }
}
