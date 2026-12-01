import CoreGraphics

enum ShellForm {
  case ear
  case live
  case menu
  case toast
  case panel

  var width: CGFloat? {
    switch self {
    case .ear, .live, .menu: nil
    case .toast: ThemeSizes.toastWidth
    case .panel: ThemeSizes.panelWidth
    }
  }

  var radius: CGFloat {
    switch self {
    case .ear, .live, .menu: ThemeRadii.notch
    case .toast: ThemeRadii.toast
    case .panel: ThemeRadii.panel
    }
  }
}
