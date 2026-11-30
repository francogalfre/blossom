import Bridge
import SwiftUI

struct TileView: View {
  let tile: Tile
  let size: TileSize

  var body: some View {
    Text(verbatim: tile.initials)
      .font(size.initials)
      .foregroundStyle(Color(tile.foreground))
      .frame(width: size.side, height: size.side)
      .background(
        Color(tile.background),
        in: RoundedRectangle(cornerRadius: size.radius, style: .continuous)
      )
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
