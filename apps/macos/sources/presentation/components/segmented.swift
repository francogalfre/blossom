import SwiftUI

struct SegmentedView<Value: Hashable>: View {
  let label: LocalizedStringKey
  let options: [(value: Value, title: LocalizedStringKey)]
  @Binding var selection: Value
  var palette = SegmentedPalette.window
  @FocusState private var focusedValue: Value?

  var body: some View {
    HStack(spacing: 0) {
      ForEach(options, id: \.value) { option in
        item(for: option.value, titled: option.title)
      }
    }
    .padding(ThemeSpacing.segmentedTrack)
    .background(
      palette.track,
      in: RoundedRectangle(cornerRadius: ThemeRadii.segmentedTrack, style: .continuous)
    )
    .accessibilityRepresentation {
      Picker(label, selection: $selection) {
        ForEach(options, id: \.value) { option in
          Text(option.title).tag(option.value)
        }
      }
      .pickerStyle(.segmented)
    }
  }

  private func item(for value: Value, titled title: LocalizedStringKey) -> some View {
    let isSelected = value == selection
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.segmentedItem, style: .continuous)

    return Button {
      selection = value
    } label: {
      Text(title)
        .font(isSelected ? ThemeTypography.bodySelected : ThemeTypography.body)
        .foregroundStyle(isSelected ? palette.selectedText : palette.text)
        .lineLimit(1)
        .padding(.horizontal, ThemeSpacing.segmentedItemEdge)
        .frame(height: ThemeSizes.segmentedItem)
        .background {
          if isSelected {
            shape.fill(palette.selection)
          }
        }
        .contentShape(shape)
        .modifier(FocusRing(outline: shape))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
    .focused($focusedValue, equals: value)
    .zIndex(focusedValue == value ? 1 : 0)
  }
}
