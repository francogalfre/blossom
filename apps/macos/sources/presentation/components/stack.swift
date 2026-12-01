import Bridge
import SwiftUI

struct StackView: View {
  let tiles: [Tile]
  let transition: AnyTransition

  var body: some View {
    HStack(spacing: -ThemeSpacing.tileOverlap) {
      ForEach(tiles, id: \.identifier) { tile in
        TileView(tile: tile, size: .regular)
          .background {
            RoundedRectangle(
              cornerRadius: ThemeRadii.tile + ThemeSizes.tileBorder,
              style: .continuous
            )
            .fill(ThemeColors.notch)
            .padding(-ThemeSizes.tileBorder)
          }
          .transition(transition)
      }
    }
  }
}
