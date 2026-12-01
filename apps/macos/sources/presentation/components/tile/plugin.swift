import Bridge
import SwiftUI

struct PluginTileView: View {
  let tile: PluginTile
  let size: TileSize

  var body: some View {
    TileFaceView(
      displayName: tile.displayName,
      initials: tile.initials,
      logo: tile.logo,
      background: ThemeColors.pluginTile,
      foreground: ThemeColors.onPluginTile,
      size: size
    )
  }
}
