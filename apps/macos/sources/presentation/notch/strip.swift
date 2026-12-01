import SwiftUI

struct StripView: View {
  let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let position = model.shownRequestPosition
    let side = position == nil ? nil : (ThemeSizes.panelWidth - model.notchSize.width) / 2
    let requestContent = ThemeMotion.requestContent(reduceMotion: reduceMotion)
    let earContent =
      position == nil ? ThemeMotion.earContent(reduceMotion: reduceMotion) : requestContent

    HStack(spacing: 0) {
      if let position {
        Text("Request \(position) of \(model.requests.count)")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .padding(.leading, ThemeSpacing.panelEdge)
          .frame(width: side, alignment: .leading)
          .transition(requestContent)
      }
      Spacer().frame(width: model.notchSize.width)
      if !model.ear.tiles.isEmpty {
        IdleView(ear: model.ear, transition: earContent)
          .fixedSize()
          .frame(width: side, alignment: .leading)
          .transition(earContent)
      }
    }
    .frame(height: model.notchSize.height)
  }
}
