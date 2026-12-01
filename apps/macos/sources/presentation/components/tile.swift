import Bridge
import SwiftUI

struct TileView: View {
  let tile: Tile
  let size: TileSize

  var body: some View {
    TileFaceView(
      displayName: tile.displayName,
      initials: tile.initials,
      logo: tile.logo,
      background: Color(tile.background),
      foreground: Color(tile.foreground),
      size: size
    )
  }
}

extension Color {
  fileprivate init(_ color: TileColor) {
    self.init(
      red: Double(color.red) / 255,
      green: Double(color.green) / 255,
      blue: Double(color.blue) / 255
    )
  }
}
