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
      SidesLayout(notchWidth: Self.notch.width, sideLimit: side) {
        Color.clear
          .frame(width: side)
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
        .focusable(false)
        .padding(.horizontal, ThemeSpacing.listHorizontal)
        .padding(.vertical, ThemeSpacing.listVertical)
    }
    .frame(width: ThemeSizes.panelWidth)
    .background(
      GeometryReader { geometry in
        SurfaceView(
          bounds: CGRect(origin: .zero, size: geometry.size),
          notch: CGRect(
            x: (geometry.size.width - Self.notch.width) / 2,
            y: 0,
            width: Self.notch.width,
            height: Self.notch.height
          ),
          radius: ShellForm.panel.radius,
          carvedDepth: 0,
          kind: .peek
        )
      }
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
    .environment(\.isInSight, false)
    .allowsHitTesting(false)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text("Preview of the notch in this theme and accent"))
  }
}
