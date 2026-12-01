import Bridge
import SwiftUI

struct TileView: View {
  let tile: Tile
  let size: TileSize
  @Environment(\.logoCatalog) private var catalog

  var body: some View {
    mark
      .frame(width: size.side, height: size.side)
      .background(
        Color(tile.background),
        in: RoundedRectangle(cornerRadius: size.radius, style: .continuous)
      )
      .accessibilityLabel(Text(verbatim: tile.displayName))
  }

  @ViewBuilder private var mark: some View {
    if let outline {
      LogoShape(outline: outline)
        .fill(Color(tile.foreground))
        .frame(width: size.logo, height: size.logo)
        .clipped()
    } else {
      Text(verbatim: tile.initials)
        .font(size.initials)
        .foregroundStyle(Color(tile.foreground))
    }
  }

  private var outline: LogoOutline? {
    switch tile.logo {
    case .path(let data): LogoOutline(pathData: data)
    case .catalog(let name): catalog.pathData(named: name).flatMap(LogoOutline.init)
    case nil: nil
    }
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
