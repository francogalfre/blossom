import SwiftUI

enum TileSize {
  case regular
  case header

  var side: CGFloat {
    switch self {
    case .regular: ThemeSizes.tile
    case .header: ThemeSizes.headerTile
    }
  }

  var logo: CGFloat {
    side * ThemeSizes.tileLogoShare
  }

  var radius: CGFloat {
    switch self {
    case .regular: ThemeRadii.tile
    case .header: ThemeRadii.headerTile
    }
  }

  var initials: Font {
    switch self {
    case .regular: ThemeTypography.tileInitials
    case .header: ThemeTypography.headerTileInitials
    }
  }
}
