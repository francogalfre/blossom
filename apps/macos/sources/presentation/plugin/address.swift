import Bridge
import SwiftUI

struct PluginLinkView: View {
  static let fill = ThemeColors.raised

  let link: PluginLink
  let accent: Accent?
  let open: () -> Void

  var body: some View {
    let shape = RoundedRectangle(cornerRadius: ThemeRadii.control, style: .continuous)

    Button(action: open) {
      HStack(alignment: .top, spacing: ThemeSpacing.rowItem) {
        VStack(alignment: .leading, spacing: ThemeSpacing.rowLine) {
          Text(verbatim: link.label)
            .font(ThemeTypography.button)
            .foregroundStyle(ThemeColors.text)
            .lineLimit(1)
          Text(verbatim: link.address)
            .font(ThemeTypography.code)
            .foregroundStyle(ThemeColors.textSecondary)
            .fixedSize(horizontal: false, vertical: true)
        }
        Spacer(minLength: 0)
        Image(systemName: ThemeSymbols.opening)
          .font(ThemeTypography.caption)
          .foregroundStyle(ThemeColors.textSecondary)
      }
      .padding(.horizontal, ThemeSpacing.listHorizontal)
      .padding(.vertical, ThemeSpacing.listVertical)
      .frame(maxWidth: .infinity, alignment: .leading)
      .background(Self.fill, in: shape)
      .overlay {
        if let accent {
          shape.strokeBorder(ThemeAccents.color(of: accent), lineWidth: ThemeSizes.focusRing)
        } else {
          shape.strokeBorder(ThemeColors.hairline, lineWidth: ThemeSizes.hairline)
        }
      }
      .contentShape(shape)
    }
    .buttonStyle(.plain)
    .accessibilityElement(children: .ignore)
    .accessibilityLabel(Text(verbatim: link.label))
    .accessibilityHint(Text("Opens \(link.address) in your browser"))
    .accessibilityAddTraits(accent == nil ? .isLink : [.isLink, .isSelected])
  }
}
