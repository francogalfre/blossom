import SwiftUI

public struct ShellView: View {
  private let model: NotchModel
  private let onInteractiveRegionChange: (InteractiveRegion?) -> Void
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var shapeFrame = CGRect.zero
  @State private var panelFrame = CGRect.null

  public init(
    model: NotchModel,
    onInteractiveRegionChange: @escaping (InteractiveRegion?) -> Void
  ) {
    self.model = model
    self.onInteractiveRegionChange = onInteractiveRegionChange
  }

  public var body: some View {
    let request = model.shownRequest?.request
    let toast = model.shownToast
    let form = model.form
    let notchCenter = model.notchSize.width / 2

    VStack(spacing: 0) {
      StripView(model: model)
      if let request {
        RequestPanelView(
          model: model,
          request: request,
          nextAgent: model.shownRequest?.nextAgent
        )
        .id(request.identifier)
        .transition(ThemeMotion.requestContent(reduceMotion: reduceMotion))
      }
      if let peek = model.shownPeek {
        PeekView(model: model, peek: peek)
          .transition(ThemeMotion.peekContent(reduceMotion: reduceMotion))
      }
      if let detail = model.shownDetail {
        DetailView(model: model, detail: detail)
          .id(detail.row.identifier)
          .transition(ThemeMotion.peekContent(reduceMotion: reduceMotion))
      }
      if let menu = model.shownMenu {
        MenuView(model: model, menu: menu)
          .padding(.leading, model.notchSize.width)
          .transition(ThemeMotion.peekContent(reduceMotion: reduceMotion))
      }
      if let toast {
        ToastMessageView(model: model, toast: toast)
          .id(toast.identifier)
          .transition(ThemeMotion.toastContent(reduceMotion: reduceMotion))
      }
    }
    .frame(width: form == .menu ? model.notchSize.width + ThemeSizes.menuWidth : form.width)
    .background(
      SurfaceView(radius: form.radius, notch: menuNotch, crossFade: ThemeMotion.crossFadeFill)
    )
    .mask(SurfaceView(radius: form.radius, notch: menuNotch, crossFade: ThemeMotion.crossFadeMask))
    .opacity(model.isHidden ? ThemeOpacity.hidden : ThemeOpacity.shown)
    .onGeometryChange(for: CGRect.self) { geometry in
      geometry.frame(in: .global)
    } action: { frame in
      shapeFrame = frame
      panelFrame = model.form == .panel ? panelFrame.union(frame) : frame
    }
    .alignmentGuide(HorizontalAlignment.center) { dimensions in
      form == .ear || form == .menu ? notchCenter : dimensions.width / 2
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    .animation(ThemeMotion.request(reduceMotion: reduceMotion), value: request)
    .animation(
      ThemeMotion.request(reduceMotion: reduceMotion),
      value: model.shownRequest?.nextAgent
    )
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownPeek)
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownDetail)
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownMenu != nil)
    .animation(
      ThemeMotion.toast(isArriving: toast != nil, reduceMotion: reduceMotion),
      value: toast
    )
    .animation(ThemeMotion.ear(reduceMotion: reduceMotion), value: model.visibleEar)
    .animation(ThemeMotion.ear(reduceMotion: reduceMotion), value: model.shownLive)
    .animation(
      model.isHidden ? ThemeMotion.ear(reduceMotion: reduceMotion) : nil,
      value: model.isHidden
    )
    .onChange(of: interactiveRegion, initial: true) { _, region in
      onInteractiveRegionChange(region)
    }
  }

  private var menuNotch: CGSize? {
    model.form == .menu ? model.notchSize : nil
  }

  private var interactiveRegion: InteractiveRegion? {
    let request = model.shownRequest
    guard model.form != .toast, model.visibleEar != nil || model.form == .panel else { return nil }
    let takesKeys = model.form == .panel || model.form == .menu
    let earFrame = shapeFrame.divided(atDistance: model.notchSize.width, from: .minXEdge).remainder
    return InteractiveRegion(
      frame: model.form == .ear || model.form == .menu ? earFrame : shapeFrame.union(panelFrame),
      canTakeKeys: takesKeys,
      hasOpenedWithoutAClick: request?.hasOpenedByItself ?? (model.shownPeek != nil),
      subject: request?.request.identifier ?? model.shownDetail?.row.identifier
    )
  }
}
