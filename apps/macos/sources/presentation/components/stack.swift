import Bridge
import SwiftUI

struct StackView: View {
  let tiles: [Tile]
  let transition: AnyTransition
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    HStack(spacing: -ThemeSpacing.tileOverlap) {
      ForEach(Array(tiles.enumerated()), id: \.element.identifier) { position, tile in
        TileView(tile: tile, size: .regular)
          .background {
            RoundedRectangle(
              cornerRadius: ThemeRadii.tile + ThemeSizes.tileBorder,
              style: .continuous
            )
            .fill(ThemeColors.notch)
            .padding(-ThemeSizes.tileBorder)
          }
          .crossFading(at: position, with: transition, reduceMotion: reduceMotion)
      }
    }
  }
}
