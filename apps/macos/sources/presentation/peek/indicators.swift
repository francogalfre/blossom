import Bridge
import SwiftUI

struct PeekIndicatorsView: View {
  let model: NotchModel

  var body: some View {
    FlowLayout(spacing: ThemeSpacing.chipItem) {
      ForEach(model.indicatingPlugins, id: \.identifier) { plugin in
        if let indicator = plugin.indicator {
          PeekIndicatorView(
            indicator: indicator,
            opens: model.hasAPanel(plugin) ? { model.openPanel(of: plugin) } : nil
          )
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding(.vertical, ThemeSpacing.indicatorStrip)
    .padding(.horizontal, ThemeSpacing.panelEdge)
    .overlay(alignment: .top) {
      HairlineView()
    }
  }
}
