import SwiftUI

public struct ShellView: View {
  private let model: NotchModel
  private let onInteractiveRegionChange: (InteractiveRegion?) -> Void
  private let onToastRegionChange: (CGRect?) -> Void
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var measure = ShapeMeasure(form: .ear, kind: .ear, frame: .zero)
  @State private var liveExtent: CGRect?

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
    let toast = model.shownToast

    shaped
      .animation(
        shape(.request, isArriving: model.shownRequest != nil), value: model.shownRequest?.request
      )
      .animation(shape(.request, isArriving: true), value: model.shownRequest?.nextAgent)
      .animation(shape(.request, isArriving: model.shownInbox != nil), value: model.shownInbox)
      .animation(shape(.peek, isArriving: model.shownPeek != nil), value: model.shownPeek)
      .animation(shape(.peek, isArriving: model.shownDetail != nil), value: model.shownDetail)
      .animation(shape(.peek, isArriving: model.shownReply != nil), value: model.shownReply)
      .animation(
        shape(.peek, isArriving: model.shownNewSession != nil), value: model.shownNewSession
      )
      .animation(
        shape(.peek, isArriving: model.shownPluginPanel != nil),
        value: model.shownPluginPanel
      )
      .animation(shape(.peek, isArriving: model.shownMenu != nil), value: model.shownMenu != nil)
      .animation(
        shape(.command, isArriving: model.shownCommandBar != nil),
        value: model.shownCommandBar
      )
      .animation(
        shape(.request, isArriving: model.shownIntroduction != nil),
        value: model.shownIntroduction?.position
      )
      .animation(shape(.toast, isArriving: toast != nil), value: toast)
      .animation(shape(.ear, isArriving: model.visibleEar != nil), value: model.visibleEar)
      .animation(shape(.ear, isArriving: model.shownLive != nil), value: model.shownLive)
      .animation(model.isHidden ? shape(.ear, isArriving: false) : nil, value: model.isHidden)
      .animation(shape(.ear, isArriving: model.isEarPointedAt), value: model.isEarPointedAt)
      .onChange(of: regionReport(of: measure), initial: true) { _, report in
        self.report(report)
      }
      .onPreferenceChange(LiveExtentKey.self) { extent in
        withAnimation(shape(.ear, isArriving: true)) {
          liveExtent = extent
        }
      }
  }

  private var shaped: some View {
    content
      .environment(\.isInSight, model.canBeSeen)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
      .background(ThemeColors.notch)
      .mask { surface }
      .opacity(model.isHidden ? ThemeOpacity.hidden : ThemeOpacity.shown)
      .onChange(of: toastRegion(of: measure), initial: true) { _, region in
        onToastRegionChange(region)
      }
      .task(id: model.indicatorRound) {
        let round = model.indicatorRound
        guard round > 0 else { return }
        try? await Task.sleep(for: .seconds(ThemeMotion.pluginIndicatorInterval))
        guard !Task.isCancelled else { return }
        model.indicatorsAged(round)
      }
      .task(id: model.isEarPointedAt) {
        guard model.isEarPointedAt else { return }
        try? await Task.sleep(for: .seconds(ThemeMotion.peekRestDelay + ThemeMotion.peekLeaveDelay))
        guard !Task.isCancelled else { return }
        model.earPointingEnded()
      }
      .task(id: model.playedCueNumber) {
        guard let number = model.playedCueNumber else { return }
        try? await Task.sleep(for: .seconds(ThemeMotion.cueHold))
        guard !Task.isCancelled else { return }
        model.cueHeld(number)
      }
  }

  private var content: some View {
    let form = model.form
    let kind = kind
    let notchCenter = model.notchSize.width / 2

    return VStack(spacing: 0) {
      StripView(model: model)
      ZStack(alignment: .top) {
        panels
      }
    }
    .frame(width: form == .menu ? model.notchSize.width + model.menuWidth : model.shapeWidth)
    .onGeometryChange(for: ShapeMeasure.self) { geometry in
      ShapeMeasure(form: form, kind: kind, frame: geometry.frame(in: .global))
    } action: { measure in
      withAnimation(shape(towards: measure)) {
        self.measure = measure
      }
      report(regionReport(of: measure))
      onToastRegionChange(toastRegion(of: measure))
    }
    .alignmentGuide(HorizontalAlignment.center) { @Sendable dimensions in
      form == .ear || form == .menu ? notchCenter : dimensions.width / 2
    }
  }

  @ViewBuilder private var panels: some View {
    if let shown = model.shownRequest {
      RequestPanelView(
        model: model,
        request: shown.request,
        nextAgent: shown.nextAgent,
        returnsToTheInbox: shown.returnsToTheInbox
      )
      .id(shown.request.identifier)
      .transition(ThemeMotion.content(of: .request, reduceMotion: reduceMotion))
    }
    if let inbox = model.shownInbox {
      InboxView(model: model, inbox: inbox)
        .transition(ThemeMotion.content(of: .request, reduceMotion: reduceMotion))
    }
    if let peek = model.shownPeek {
      PeekView(model: model, peek: peek)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let detail = model.shownDetail {
      DetailView(model: model, detail: detail)
        .id(detail.row.identifier)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let reply = model.shownReply {
      ReplyPanelView(model: model, reply: reply)
        .id(reply.detail.row.identifier)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let form = model.shownNewSession {
      NewSessionPanelView(model: model, form: form)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let plugin = model.shownPluginPanel {
      PluginPanelView(model: model, panel: plugin)
        .id(plugin.pluginIdentifier)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let introduction = model.shownIntroduction {
      IntroductionView(model: model, introduction: introduction)
        .id(introduction.position)
        .transition(ThemeMotion.content(of: .request, reduceMotion: reduceMotion))
    }
    if let menu = model.shownMenu {
      MenuView(model: model, menu: menu)
        .padding(.leading, model.notchSize.width)
        .transition(ThemeMotion.content(of: .peek, reduceMotion: reduceMotion))
    }
    if let bar = model.shownCommandBar {
      CommandBarView(model: model, bar: bar)
        .transition(ThemeMotion.content(of: .command, reduceMotion: reduceMotion))
    }
    if let toast = model.shownToast {
      ToastMessageView(model: model, toast: toast)
        .id(toast.arrival)
        .transition(ThemeMotion.content(of: .toast, reduceMotion: reduceMotion))
    }
  }

  private var kind: SurfaceKind {
    if model.shownRequest != nil || model.shownInbox != nil || model.shownIntroduction != nil {
      return .request
    }
    switch model.form {
    case .ear, .live: return .ear
    case .menu, .panel: return .peek
    case .command: return .command
    case .toast: return .toast
    }
  }

  private func shape(_ kind: SurfaceKind, isArriving: Bool) -> Animation? {
    ThemeMotion.shape(kind, isArriving: isArriving, reduceMotion: reduceMotion)
  }

  private var surface: some View {
    GeometryReader { geometry in
      if !measure.frame.isEmpty {
        let canvas = geometry.frame(in: .global)
        let notch = CGRect(
          x: (geometry.size.width - model.notchSize.width) / 2,
          y: 0,
          width: model.notchSize.width,
          height: model.notchSize.height
        )
        SurfaceView(
          bounds: swollen(
            drawn(measure).offsetBy(dx: -canvas.minX, dy: -canvas.minY), notch: notch),
          notch: notch,
          radius: measure.form.radius,
          carvedDepth: measure.form.carvedDepth,
          kind: measure.kind
        )
      }
    }
  }

  private func drawn(_ measure: ShapeMeasure) -> CGRect {
    guard measure.form == .live, let liveExtent else { return measure.frame }
    let leading = max(liveExtent.minX, measure.frame.minX)
    let trailing = min(liveExtent.maxX, measure.frame.maxX)
    guard leading < trailing else { return measure.frame }
    return CGRect(
      x: leading,
      y: measure.frame.minY,
      width: trailing - leading,
      height: measure.frame.height
    )
  }

  private func shape(towards measure: ShapeMeasure) -> Animation? {
    let drawn = self.measure.frame
    let isArriving =
      measure.frame.height > drawn.height
      || (measure.frame.height == drawn.height && measure.frame.width >= drawn.width)
    return shape(isArriving ? measure.kind : self.measure.kind, isArriving: isArriving)
  }

  private func toastRegion(of measure: ShapeMeasure) -> CGRect? {
    model.form == .toast && measure.form == .toast ? measure.frame : nil
  }

  private func report(_ report: RegionReport) {
    if report.isOfTheShapeThatIsDrawn {
      onInteractiveRegionChange(report.region)
    }
  }

  private func swollen(_ bounds: CGRect, notch: CGRect) -> CGRect {
    guard model.isEarPointedAt, !reduceMotion else { return bounds }
    return EarSwell.bounds(bounds, notch: notch, form: model.form, freeSide: model.liveSideLimit)
  }

  private var isOpen: Bool {
    model.form == .panel || model.form == .menu || model.form == .command
  }

  private func regionReport(of measure: ShapeMeasure) -> RegionReport {
    RegionReport(
      region: interactiveRegion(of: measure),
      isOfTheShapeThatIsDrawn: measure.form == model.form
    )
  }

  private func interactiveRegion(of measure: ShapeMeasure) -> InteractiveRegion? {
    let request = model.shownRequest
    let introduction = model.shownIntroduction
    let isAPanel = model.form == .panel || model.form == .command
    let offersAReply = model.form == .toast && model.shownToast?.replySessionIdentifier != nil
    guard model.form != .toast || offersAReply,
      model.visibleEar != nil || isAPanel || offersAReply
    else { return nil }
    let earFrame = measure.frame.divided(atDistance: model.notchSize.width, from: .minXEdge)
      .remainder
    return InteractiveRegion(
      frame: model.form == .ear || model.form == .menu ? earFrame : drawn(measure),
      canTakeKeys: isOpen,
      takesTheKeyboard: model.form == .command || model.isRenaming || model.isTypingAnAnswer
        || model.isWritingAReply || model.isWritingANewSession,
      hasOpenedWithoutAClick: request?.hasOpenedByItself ?? model.shownInbox?.hasOpenedByItself
        ?? model.shownPeek?.hasOpenedByItself ?? model.shownPluginPanel?.hasOpenedByItself
        ?? (introduction != nil),
      keepsTheKeysWhereItWas: model.keepsTheKeysWhereThePanelWas,
      subject: request?.request.identifier ?? model.inboxSubject ?? model.shownDetail?.row
        .identifier
        ?? model.replySubject ?? model.newSessionSubject ?? model.pluginPanelSubject
        ?? model.introductionSubject
    )
  }
}
