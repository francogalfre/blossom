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
    let request = model.shownRequest
    let notchCenter = model.notchSize.width / 2
    let radius = request == nil ? ThemeRadii.notch : ThemeRadii.panel
    let shape = UnevenRoundedRectangle(bottomLeadingRadius: radius, bottomTrailingRadius: radius)

    VStack(spacing: 0) {
      StripView(model: model)
      if let request {
        RequestPanelView(model: model, request: request)
          .id(request.identifier)
          .transition(ThemeMotion.requestContent(reduceMotion: reduceMotion))
      }
    }
    .frame(width: request == nil ? nil : ThemeSizes.panelWidth)
    .background(ThemeColors.notch, in: shape)
    .clipShape(shape)
    .onGeometryChange(for: CGRect.self) { geometry in
      geometry.frame(in: .global)
    } action: { frame in
      shapeFrame = frame
    }
    .alignmentGuide(HorizontalAlignment.center) { dimensions in
      request == nil ? notchCenter : dimensions.width / 2
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    .animation(
      ThemeMotion.request(reduceMotion: reduceMotion),
      value: [request, model.nextRequest]
    )
    .animation(ThemeMotion.ear(reduceMotion: reduceMotion), value: model.ear)
    .onChange(of: interactiveRegion, initial: true) { _, region in
      onInteractiveRegionChange(region)
    }
  }

  private var interactiveRegion: InteractiveRegion? {
    guard !model.requests.isEmpty else { return nil }
    let request = model.shownRequest
    return InteractiveRegion(
      frame: shapeFrame,
      canTakeKeys: request != nil,
      subject: request?.identifier
    )
  }
}
