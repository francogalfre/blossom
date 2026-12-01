import Bridge
import SwiftUI

struct AccentSwatchesView: View {
  private static let accents: [(accent: Accent, name: LocalizedStringKey)] = [
    (.bloom, "Bloom"),
    (.violet, "Violet"),
    (.sky, "Sky"),
    (.graphite, "Graphite"),
  ]

  let label: LocalizedStringKey
  @Binding var selection: Accent

  var body: some View {
    HStack(spacing: ThemeSpacing.swatchItem) {
      ForEach(Self.accents, id: \.accent) { option in
        swatch(of: option.accent)
      }
    }
    .accessibilityRepresentation {
      Picker(label, selection: $selection) {
        ForEach(Self.accents, id: \.accent) { option in
          Text(option.name).tag(option.accent)
        }
      }
      .pickerStyle(.radioGroup)
    }
  }

  private func swatch(of accent: Accent) -> some View {
    let isSelected = accent == selection
    let side = isSelected ? ThemeSizes.selectedSwatch : ThemeSizes.swatch

    return Button {
      selection = accent
    } label: {
      Circle()
        .fill(ThemeAccents.color(of: accent))
        .frame(width: side, height: side)
        .overlay {
          if isSelected {
            Circle()
              .strokeBorder(ThemeWindowColors.text, lineWidth: ThemeSizes.selectedSwatchRing)
          }
        }
        .contentShape(Circle())
        .modifier(FocusRing(outline: Circle()))
    }
    .buttonStyle(.plain)
    .focusEffectDisabled()
  }
}
