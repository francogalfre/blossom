import CoreGraphics

enum EarSwell {
  static func bounds(
    _ bounds: CGRect,
    notch: CGRect,
    form: ShellForm,
    freeSide: CGFloat
  ) -> CGRect {
    let growth = ThemeSizes.pointedEarGrowth
    switch form {
    case .ear:
      let side = min(growth.width, max(freeSide - (bounds.maxX - notch.maxX), 0))
      return CGRect(
        x: bounds.minX,
        y: bounds.minY,
        width: bounds.width + side,
        height: bounds.height + growth.height
      )
    case .live:
      let leading = min(growth.width, max(freeSide - (notch.minX - bounds.minX), 0))
      let trailing = min(growth.width, max(freeSide - (bounds.maxX - notch.maxX), 0))
      return CGRect(
        x: bounds.minX - leading,
        y: bounds.minY,
        width: bounds.width + leading + trailing,
        height: bounds.height + growth.height
      )
    case .menu, .toast, .panel, .command:
      return bounds
    }
  }
}
