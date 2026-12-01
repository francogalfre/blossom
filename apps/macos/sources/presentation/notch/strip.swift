import SwiftUI

struct StripView: View {
  let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let request = model.shownRequest
    let side = request == nil ? nil : (ThemeSizes.panelWidth - model.notchSize.width) / 2
    let requestContent = ThemeMotion.requestContent(reduceMotion: reduceMotion)
    let earContent =
      request == nil ? ThemeMotion.earContent(reduceMotion: reduceMotion) : requestContent

    HStack(spacing: 0) {
      if let request {
        Text("Request \(Int(request.position)) of \(Int(request.count))")
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
          .lineLimit(1)
          .padding(.leading, ThemeSpacing.panelEdge)
          .frame(width: side, alignment: .leading)
          .transition(requestContent)
      }
      Spacer().frame(width: model.notchSize.width)
      if let ear = model.visibleEar {
        IdleView(ear: ear, transition: earContent)
          .fixedSize()
          .frame(width: side, alignment: .leading)
          .transition(earContent)
      }
    }
    .frame(height: model.notchSize.height)
  }
}
