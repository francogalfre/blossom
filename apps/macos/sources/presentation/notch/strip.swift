import SwiftUI

struct StripView: View {
  let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let position = model.shownRequestPosition
    let side = position == nil ? nil : (ThemeSizes.panelWidth - model.notchSize.width) / 2

    HStack(spacing: 0) {
      if let position {
        Text("Request \(position) of \(model.requests.count)")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .padding(.leading, ThemeSpacing.panelEdge)
          .frame(width: side, alignment: .leading)
          .transition(ThemeMotion.requestContent(reduceMotion: reduceMotion))
      }
      Color.clear.frame(width: model.notchSize.width)
      if !model.ear.tiles.isEmpty {
        IdleView(ear: model.ear)
          .fixedSize()
          .frame(width: side, alignment: .leading)
      }
    }
    .frame(height: model.notchSize.height)
  }
}
