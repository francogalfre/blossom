import SwiftUI

struct HairlineView: View {
  var body: some View {
    Rectangle()
      .fill(ThemeColors.hairline)
      .frame(height: ThemeSizes.hairline)
  }
}
