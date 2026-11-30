import SwiftUI

public struct ShellView: View {
  private let model: NotchModel
  @Environment(\.accessibilityReduceMotion) private var reduceMotion

  public init(model: NotchModel) {
    self.model = model
  }

  public var body: some View {
    HStack(spacing: 0) {
      Color.clear.frame(width: model.notchSize.width)
      if !model.ear.tiles.isEmpty {
        IdleView(tiles: model.ear.tiles)
      }
    }
    .frame(height: model.notchSize.height)
    .background(
      ThemeColors.notch,
      in: UnevenRoundedRectangle(
        bottomLeadingRadius: ThemeRadii.notch,
        bottomTrailingRadius: ThemeRadii.notch
      )
    )
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .animation(ThemeMotion.ear(reduceMotion: reduceMotion), value: model.ear)
  }
}
