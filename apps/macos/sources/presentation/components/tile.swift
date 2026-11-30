import Bridge
import SwiftUI

struct TileView: View {
  let tile: Tile

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.tile, style: .continuous)

    Text(verbatim: tile.initials)
      .font(ThemeTypography.tileInitials)
      .foregroundStyle(Color(tile.foreground))
      .frame(width: ThemeSizes.tile, height: ThemeSizes.tile)
      .background(Color(tile.background), in: shape)
      .overlay(shape.strokeBorder(ThemeColors.notch, lineWidth: ThemeSizes.tileBorder))
      .accessibilityLabel(Text(verbatim: tile.displayName))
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
