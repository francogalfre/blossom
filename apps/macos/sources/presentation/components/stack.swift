import Bridge
import SwiftUI

struct StackView: View {
  let tiles: [Tile]

  var body: some View {
    HStack(spacing: -ThemeSpacing.tileOverlap) {
      ForEach(tiles, id: \.identifier) { tile in
        TileView(tile: tile)
      }
    }
  }
}
