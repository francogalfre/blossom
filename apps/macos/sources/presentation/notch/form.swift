import CoreGraphics

enum ShellForm {
  case ear
  case live
  case menu
  case toast
  case panel
  case command

  var width: CGFloat? {
    switch self {
    case .ear, .live, .menu: nil
    case .toast: ThemeSizes.toastWidth
    case .panel: ThemeSizes.panelWidth
    case .command: ThemeSizes.commandBarWidth
    }
  }

  var radius: CGFloat {
    switch self {
    case .ear, .live, .menu: ThemeRadii.notch
    case .toast: ThemeRadii.toast
    case .panel, .command: ThemeRadii.panel
    }
  }

  var carvedDepth: CGFloat {
    self == .menu ? ThemeSizes.canvas.height : 0
  }
}
