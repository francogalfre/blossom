import Bridge
import SwiftUI

struct AdapterTileView: View {
  let tile: Tile?
  let isOn: Bool

  var body: some View {
    if let tile {
      TileView(tile: tile, size: .settings)
        .opacity(isOn ? ThemeOpacity.shown : ThemeOpacity.disabled)
    } else {
      RoundedRectangle(cornerRadius: TileSize.settings.radius, style: .continuous)
        .strokeBorder(ThemeWindowColors.border, lineWidth: ThemeSizes.hairline)
        .frame(width: TileSize.settings.side, height: TileSize.settings.side)
    }
  }
}
