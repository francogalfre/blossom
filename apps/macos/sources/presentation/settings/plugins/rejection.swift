import Bridge
import SwiftUI

struct PluginRejectionView: View {
  let rejection: PluginRejection

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      Text("\(rejection.fileName) could not be added")
        .font(ThemeTypography.rowTitle)
        .foregroundStyle(ThemeWindowColors.text)
        .lineLimit(1)
        .truncationMode(.middle)
      PluginFailureView(failure: rejection.failure)
        .padding(.top, ThemeSpacing.adapterLine)
    }
    .padding(ThemeSpacing.rowEdge)
  }
}
