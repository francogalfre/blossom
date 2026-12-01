import SwiftUI

struct SettingsGroupView<Rows: View>: View {
  let caption: LocalizedStringKey
  @ViewBuilder let rows: Rows

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.groupCaption) {
      Text(caption)
        .font(ThemeTypography.caption)
        .foregroundStyle(ThemeWindowColors.textTertiary)
        .accessibilityAddTraits(.isHeader)
      VStack(spacing: 0) {
        rows
      }
      .modifier(SettingsContainer())
    }
  }
}
