import SwiftUI

public struct ShellView: View {
  private let model: NotchModel
  private let onInteractiveRegionChange: (InteractiveRegion?) -> Void
  private let onToastRegionChange: (CGRect?) -> Void
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var measure = ShapeMeasure(form: .ear, frame: .zero)

  public init(
    model: NotchModel,
    onInteractiveRegionChange: @escaping (InteractiveRegion?) -> Void,
    onToastRegionChange: @escaping (CGRect?) -> Void
  ) {
    self.model = model
    self.onInteractiveRegionChange = onInteractiveRegionChange
    self.onToastRegionChange = onToastRegionChange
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
      if let plugin = model.shownPluginPanel {
        PluginPanelView(model: model, panel: plugin)
          .id(plugin.pluginIdentifier)
          .transition(ThemeMotion.peekContent(reduceMotion: reduceMotion))
      }
      if let introduction = model.shownIntroduction {
        IntroductionView(model: model, introduction: introduction)
          .id(introduction.position)
          .transition(ThemeMotion.requestContent(reduceMotion: reduceMotion))
      }
      if let menu = model.shownMenu {
        MenuView(model: model, menu: menu)
          .padding(.leading, model.notchSize.width)
          .transition(ThemeMotion.peekContent(reduceMotion: reduceMotion))
      }
      if let bar = model.shownCommandBar {
        CommandBarView(model: model, bar: bar)
          .transition(ThemeMotion.commandContent(reduceMotion: reduceMotion))
      }
      if let toast {
        ToastMessageView(model: model, toast: toast)
          .id(toast.arrival)
          .transition(ThemeMotion.toastContent(reduceMotion: reduceMotion))
      }
    }
    .frame(width: form == .menu ? model.notchSize.width + model.menuWidth : model.shapeWidth)
    .background(
      SurfaceView(
        radius: form.radius,
        notch: model.notchSize,
        carvedDepth: form.carvedDepth,
        crossFade: ThemeMotion.crossFadeFill
      )
    )
    .mask(
      SurfaceView(
        radius: form.radius,
        notch: model.notchSize,
        carvedDepth: form.carvedDepth,
        crossFade: ThemeMotion.crossFadeMask
      )
    )
    .opacity(model.isHidden ? ThemeOpacity.hidden : ThemeOpacity.shown)
    .onGeometryChange(for: ShapeMeasure.self) { geometry in
      ShapeMeasure(form: form, frame: geometry.frame(in: .global))
    } action: { measure in
      self.measure = measure
    }
    .alignmentGuide(HorizontalAlignment.center) { dimensions in
      form == .ear || form == .menu ? notchCenter : dimensions.width / 2
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    .task(id: model.indicatorRound) {
      let round = model.indicatorRound
      guard round > 0 else { return }
      try? await Task.sleep(for: .seconds(ThemeMotion.pluginIndicatorInterval))
      guard !Task.isCancelled else { return }
      model.indicatorsAged(round)
    }
    .task(id: model.playedCueNumber) {
      guard let number = model.playedCueNumber else { return }
      try? await Task.sleep(for: .seconds(ThemeMotion.cueHold))
      guard !Task.isCancelled else { return }
      model.cueHeld(number)
    }
    .animation(ThemeMotion.request(reduceMotion: reduceMotion), value: request)
    .animation(
      ThemeMotion.request(reduceMotion: reduceMotion),
      value: model.shownRequest?.nextAgent
    )
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownPeek)
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownDetail)
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownPluginPanel)
    .animation(ThemeMotion.peek(reduceMotion: reduceMotion), value: model.shownMenu != nil)
    .animation(ThemeMotion.command(reduceMotion: reduceMotion), value: model.shownCommandBar)
    .animation(
      ThemeMotion.request(reduceMotion: reduceMotion),
      value: model.shownIntroduction?.position
    )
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
    .onChange(of: regionReport, initial: true) { _, report in
      if report.isOfTheShapeThatIsDrawn {
        onInteractiveRegionChange(report.region)
      }
    }
    .onChange(of: toastRegion, initial: true) { _, region in
      onToastRegionChange(region)
    }
  }

  private var toastRegion: CGRect? {
    model.form == .toast && measure.form == .toast ? measure.frame : nil
  }

  private var isOpen: Bool {
    model.form == .panel || model.form == .menu || model.form == .command
  }

  private var regionReport: RegionReport {
    RegionReport(region: interactiveRegion, isOfTheShapeThatIsDrawn: measure.form == model.form)
  }

  private var interactiveRegion: InteractiveRegion? {
    let request = model.shownRequest
    let introduction = model.shownIntroduction
    let isAPanel = model.form == .panel || model.form == .command
    guard model.form != .toast, model.visibleEar != nil || isAPanel else { return nil }
    let earFrame = measure.frame.divided(atDistance: model.notchSize.width, from: .minXEdge)
      .remainder
    return InteractiveRegion(
      frame: model.form == .ear || model.form == .menu ? earFrame : measure.frame,
      canTakeKeys: isOpen,
      takesTheKeyboard: model.form == .command,
      hasOpenedWithoutAClick: request?.hasOpenedByItself
        ?? model.shownPeek?.hasOpenedByItself ?? model.shownPluginPanel?.hasOpenedByItself
        ?? (introduction != nil),
      keepsTheKeysWhereItWas: model.keepsTheKeysWhereThePanelWas,
      subject: request?.request.identifier ?? model.shownDetail?.row.identifier
        ?? model.pluginPanelSubject ?? model.introductionSubject
    )
  }
}
