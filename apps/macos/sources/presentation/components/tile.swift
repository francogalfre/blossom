import Bridge
import SwiftUI

struct TileView: View {
  let tile: Tile
  let size: TileSize

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: size.radius, style: .continuous)

    mark
      .frame(width: size.side, height: size.side)
      .clipShape(shape)
      .background(Color(tile.background), in: shape)
      .accessibilityElement()
      .accessibilityLabel(Text(verbatim: tile.displayName))
  }

  @ViewBuilder private var mark: some View {
    if let outline {
      LogoShape(outline: outline)
        .fill(Color(tile.foreground))
        .frame(width: size.logo, height: size.logo)
    } else {
      Text(verbatim: tile.initials)
        .font(size.initials)
        .foregroundStyle(Color(tile.foreground))
    }
  }

  private var outline: LogoOutline? {
    guard case .path(let data) = tile.logo else { return nil }
    return LogoOutline(pathData: data)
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
