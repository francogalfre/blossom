import SwiftUI

struct SettingsGroupView<Rows: View>: View {
  private let caption: LocalizedStringKey
  private let note: LocalizedStringResource?
  private let rows: Rows

  init(
    caption: LocalizedStringKey,
    note: LocalizedStringResource? = nil,
    @ViewBuilder rows: () -> Rows
  ) {
    self.caption = caption
    self.note = note
    self.rows = rows()
  }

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
      if let note {
        Text(note)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .fixedSize(horizontal: false, vertical: true)
      }
    }
  }
}
