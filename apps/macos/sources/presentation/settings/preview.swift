import Bridge
import SwiftUI

struct AppearancePreviewView: View {
  private static let preview = appearancePreview()
  private static let notch = CGSize(
    width: ThemeSizes.virtualNotchWidth,
    height: ThemeSizes.previewNotchHeight
  )

  let accent: Accent

  var body: some View {
    let side = (ThemeSizes.panelWidth - Self.notch.width) / 2

    VStack(spacing: 0) {
      HStack(spacing: 0) {
        Spacer()
          .frame(width: side + Self.notch.width)
        IdleView(
          ear: Self.preview.ear,
          transition: .identity,
          trailingPadding: ThemeSpacing.panelEdge
        )
        .fixedSize()
        .frame(width: side, alignment: .trailing)
      }
      .frame(height: Self.notch.height)
      SessionRowView(row: Self.preview.row, accent: accent) {}
        .padding([.horizontal, .bottom], ThemeSpacing.panelEdge)
    }
    .frame(width: ThemeSizes.panelWidth)
    .background(
      SurfaceView(
        radius: ShellForm.panel.radius,
        notch: Self.notch,
        carvedDepth: 0,
        crossFade: .identity
      )
    )
    .frame(maxWidth: .infinity)
    .padding(.bottom, ThemeSpacing.rowEdge)
    .background(alignment: .top) {
      Rectangle()
        .fill(ThemeWindowColors.sidebar)
        .frame(height: Self.notch.height)
    }
    .clipShape(
      UnevenRoundedRectangle(
        topLeadingRadius: ThemeRadii.container,
        topTrailingRadius: ThemeRadii.container,
        style: .continuous
      )
    )
    .allowsHitTesting(false)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text("Preview of the notch in this theme and accent"))
  }
}
