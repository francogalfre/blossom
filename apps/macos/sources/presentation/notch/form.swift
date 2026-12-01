import CoreGraphics

enum ShellForm {
  case ear
  case live
  case toast
  case panel

  var width: CGFloat? {
    switch self {
    case .ear, .live: nil
    case .toast: ThemeSizes.toastWidth
    case .panel: ThemeSizes.panelWidth
    }
  }

  var radius: CGFloat {
    switch self {
    case .ear, .live: ThemeRadii.notch
    case .toast: ThemeRadii.toast
    case .panel: ThemeRadii.panel
    }
  }
}
