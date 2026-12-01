import Bridge
import SwiftUI

struct PluginFailureView: View {
  let failure: PluginFailure

  var body: some View {
    VStack(alignment: .leading, spacing: ThemeSpacing.adapterLine) {
      sentence
        .font(ThemeTypography.body)
        .foregroundStyle(ThemeWindowColors.textSecondary)
        .fixedSize(horizontal: false, vertical: true)
      if let detail {
        Text(verbatim: detail)
          .font(ThemeTypography.code)
          .foregroundStyle(ThemeWindowColors.textTertiary)
          .lineLimit(ThemeSizes.pluginDetailLineLimit)
          .fixedSize(horizontal: false, vertical: true)
          .accessibilityLabel(Text("It said: \(detail)"))
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.stoppedVertical)
    .background(
      ThemeWindowColors.controlFill,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
  }

  private var sentence: Text {
    switch failure {
    case .unreadable:
      Text("Blossom could not read it as a plugin.")
    case .tooLarge:
      Text("It is larger than a plugin may be, or would take too long to prepare.")
    case .unsupported:
      Text("It holds something a plugin may not have.")
    case .exhausted:
      Text("It ran out of time or memory before it answered.")
    case .incompatible(let contractVersion):
      Text(
        "It speaks version \(Int(contractVersion)) of the plugin contract, which this Blossom does not."
      )
    case .invalid:
      Text("It described itself or answered in a way Blossom could not accept.")
    case .notStored:
      Text("Blossom could not copy it into its plugins folder.")
    case .mismatched:
      Text("It is not the plugin the catalog described, so it was not added.")
    }
  }

  private var detail: String? {
    switch failure {
    case .unreadable(let detail), .unsupported(let detail), .invalid(let detail),
      .notStored(let detail), .mismatched(let detail):
      detail
    case .tooLarge, .exhausted, .incompatible:
      nil
    }
  }
}
