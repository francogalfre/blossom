import Bridge
import SwiftUI

struct CatalogFaultView: View {
  let failure: CatalogFailure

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
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading)
    .padding(.horizontal, ThemeSpacing.rowEdge)
    .padding(.vertical, ThemeSpacing.stoppedVertical)
    .background(
      ThemeWindowColors.controlFill,
      in: RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)
    )
    .accessibilityElement(children: .combine)
  }

  private var sentence: Text {
    switch failure {
    case .unconfigured:
      Text("This build of Blossom has no catalog set up, so it reads nothing.")
    case .unpublished:
      Text("Nothing is published in the catalog yet.")
    case .unreachable:
      Text("Blossom could not reach the catalog.")
    case .answered(let status):
      Text("The catalog answered with the status \(Int(status)), so nothing changed.")
    case .tooLarge:
      Text("The catalog sent more than Blossom reads, so nothing changed.")
    case .unsigned:
      Text("The catalog is not signed by a key this Blossom trusts, so nothing changed.")
    case .malformed:
      Text("The catalog is signed but breaks a rule, so nothing changed.")
    case .older(let accepted, let served):
      Text(
        "The catalog served list \(Int(served)), older than list \(Int(accepted)) that Blossom already accepted, so nothing changed."
      )
    case .rewritten(let sequence):
      Text(
        "The catalog served list \(Int(sequence)) again with other contents, so nothing changed.")
    case .altered:
      Text("A file downloaded is not the one the catalog names, so nothing was added or installed.")
    }
  }

  private var detail: String? {
    switch failure {
    case .unreachable(let detail), .malformed(let detail):
      detail
    case .unconfigured, .unpublished, .answered, .tooLarge, .unsigned, .older, .rewritten, .altered:
      nil
    }
  }
}
