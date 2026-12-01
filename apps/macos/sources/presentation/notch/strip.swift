import SwiftUI

struct StripView: View {
  let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  var body: some View {
    let request = model.shownRequest
    let toast = model.shownToast
    let side = model.form.width.map { ($0 - model.notchSize.width) / 2 }
    let requestContent = ThemeMotion.requestContent(reduceMotion: reduceMotion)
    let toastContent = ThemeMotion.toastContent(reduceMotion: reduceMotion)
    let earContent =
      request == nil ? ThemeMotion.earContent(reduceMotion: reduceMotion) : requestContent

    HStack(spacing: 0) {
      ZStack {
        if let request {
          Text("Request \(Int(request.position)) of \(Int(request.count))")
            .font(ThemeTypography.caption)
            .foregroundStyle(ThemeColors.textSecondary)
            .lineLimit(1)
            .padding(.leading, ThemeSpacing.panelEdge)
            .frame(maxWidth: .infinity, alignment: .leading)
            .transition(requestContent)
        }
      }
      .frame(width: side)
      Spacer().frame(width: model.notchSize.width)
      if let toast {
        ToastEdgeView(toast: toast)
          .id(toast.identifier)
          .fixedSize()
          .frame(width: side, alignment: .trailing)
          .transition(toastContent)
      } else if let ear = model.visibleEar {
        IdleView(ear: ear, transition: earContent)
          .fixedSize()
          .frame(width: side, alignment: .leading)
          .transition(earContent)
      }
    }
    .frame(height: model.notchSize.height)
  }
}
