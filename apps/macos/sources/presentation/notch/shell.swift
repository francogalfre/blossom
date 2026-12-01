import SwiftUI

public struct ShellView: View {
  private let model: NotchModel
  private let onInteractiveRegionChange: (InteractiveRegion?) -> Void
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var shapeFrame = CGRect.zero

  public init(
    model: NotchModel,
    onInteractiveRegionChange: @escaping (InteractiveRegion?) -> Void
  ) {
    self.model = model
    self.onInteractiveRegionChange = onInteractiveRegionChange
  }

  public var body: some View {
    let request = model.shownRequest?.request
    let notchCenter = model.notchSize.width / 2
    let radius = request == nil ? ThemeRadii.notch : ThemeRadii.panel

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
    }
    .frame(width: request == nil ? nil : ThemeSizes.panelWidth)
    .background(SurfaceView(radius: radius, crossFade: ThemeMotion.crossFadeFill))
    .mask(SurfaceView(radius: radius, crossFade: ThemeMotion.crossFadeMask))
    .onGeometryChange(for: CGRect.self) { geometry in
      geometry.frame(in: .global)
    } action: { frame in
      shapeFrame = frame
    }
    .alignmentGuide(HorizontalAlignment.center) { dimensions in
      request == nil ? notchCenter : dimensions.width / 2
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    .animation(ThemeMotion.request(reduceMotion: reduceMotion), value: request)
    .animation(
      ThemeMotion.request(reduceMotion: reduceMotion),
      value: model.shownRequest?.nextAgent
    )
    .animation(ThemeMotion.ear(reduceMotion: reduceMotion), value: model.visibleEar)
    .onChange(of: interactiveRegion, initial: true) { _, region in
      onInteractiveRegionChange(region)
    }
  }

  private var interactiveRegion: InteractiveRegion? {
    let request = model.shownRequest
    guard model.visibleEar != nil || request != nil else { return nil }
    return InteractiveRegion(
      frame: shapeFrame,
      canTakeKeys: request != nil,
      hasOpenedByItself: request?.hasOpenedByItself ?? false,
      subject: request?.request.identifier
    )
  }
}
