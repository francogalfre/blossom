import Bridge
import SwiftUI

struct TileFaceView: View {
  let displayName: String
  let initials: String
  let logo: Logo?
  let background: Color
  let foreground: Color
  let size: TileSize
  @Environment(\.logoCatalog) private var catalog

  var body: some View {
    mark
      .frame(width: size.side, height: size.side)
      .background(
        background,
        in: RoundedRectangle(cornerRadius: size.radius, style: .continuous)
      )
      .accessibilityLabel(Text(verbatim: displayName))
  }

  @ViewBuilder private var mark: some View {
    if let outline {
      LogoShape(outline: outline)
        .fill(foreground)
        .frame(width: size.logo, height: size.logo)
        .clipped()
    } else {
      Text(verbatim: initials)
        .font(size.initials)
        .foregroundStyle(foreground)
    }
  }

  private var outline: LogoOutline? {
    logo.flatMap(catalog.outline(of:))
  }
}
