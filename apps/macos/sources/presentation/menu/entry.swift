import SwiftUI

struct MenuEntryView<Trailing: View>: View {
  let label: LocalizedStringKey
  let isSelected: Bool
  let choose: () -> Void
  @ViewBuilder let trailing: Trailing
  @State private var isUnderThePointer = false

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.row, style: .continuous)

    Button(action: choose) {
      HStack(spacing: ThemeSpacing.rowItem) {
        Text(label)
          .font(ThemeTypography.body)
          .foregroundStyle(ThemeColors.text)
          .lineLimit(1)
        Spacer(minLength: ThemeSpacing.rowItem)
        trailing
      }
      .padding(.horizontal, ThemeSpacing.listRowEdge)
      .frame(height: ThemeSizes.control)
      .background(
        isUnderThePointer || isSelected ? ThemeColors.raised : ThemeColors.notch,
        in: shape
      )
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .onHover { isUnderThePointer = $0 }
    .accessibilityAddTraits(isSelected ? .isSelected : [])
  }
}
