import Bridge
import SwiftUI

struct StackView: View {
  let tiles: [Tile]

  var body: some View {
    let border = RoundedRectangle(cornerRadius: ThemeRadii.tile, style: .continuous)
      .strokeBorder(ThemeColors.notch, lineWidth: ThemeSizes.tileBorder)

    HStack(spacing: -ThemeSpacing.tileOverlap) {
      ForEach(tiles, id: \.identifier) { tile in
        TileView(tile: tile, size: .regular)
          .overlay(border)
      }
    }
  }
}
