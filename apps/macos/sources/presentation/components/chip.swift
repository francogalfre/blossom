import SwiftUI

struct ChipView: View {
  let label: LocalizedStringKey
  let color: Color
  let border: Color

  var body: some View {
    Text(label)
      .font(ThemeTypography.label)
      .foregroundStyle(color)
      .modifier(ChipOutline(border: border))
      .fixedSize()
  }
}
