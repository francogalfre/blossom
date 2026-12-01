import CoreGraphics

enum ShellForm {
  case ear
  case toast
  case panel

  var width: CGFloat? {
    switch self {
    case .ear: nil
    case .toast: ThemeSizes.toastWidth
    case .panel: ThemeSizes.panelWidth
    }
  }

  var radius: CGFloat {
    switch self {
    case .ear: ThemeRadii.notch
    case .toast: ThemeRadii.toast
    case .panel: ThemeRadii.panel
    }
  }
}
