import SwiftUI

enum TileSize {
  case regular
  case header
  case settings

  var side: CGFloat {
    switch self {
    case .regular: ThemeSizes.tile
    case .header: ThemeSizes.headerTile
    case .settings: ThemeSizes.settingsTile
    }
  }

  var logo: CGFloat {
    side * ThemeSizes.tileLogoShare
  }

  var radius: CGFloat {
    switch self {
    case .regular: ThemeRadii.tile
    case .header: ThemeRadii.headerTile
    case .settings: ThemeRadii.settingsTile
    }
  }

  var initials: Font {
    switch self {
    case .regular: ThemeTypography.tileInitials
    case .header: ThemeTypography.headerTileInitials
    case .settings: ThemeTypography.settingsTileInitials
    }
  }
}
