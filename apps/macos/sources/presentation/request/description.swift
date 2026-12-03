import Bridge
import SwiftUI

struct RequestDescriptionView: View {
  let description: RequestDescription
  let measure:
    (_ contentHeight: CGFloat, _ visibleHeight: CGFloat, _ contentBottom: CGFloat) -> Void
  @State private var visibleHeight: CGFloat = 0
  @State private var content = CGRect.zero

  var body: some View {
    ScrollView {
      Text(Self.attributed(description))
        .font(ThemeTypography.requestCode)
        .foregroundStyle(ThemeColors.text)
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.vertical, ThemeSpacing.codeVertical)
        .padding(.horizontal, ThemeSpacing.codeHorizontal)
        .onGeometryChange(for: CGRect.self) { geometry in
          geometry.frame(in: .named(Self.space))
        } action: { frame in
          content = frame
          report()
        }
    }
    .coordinateSpace(.named(Self.space))
    .frame(
      minHeight: min(content.height, ThemeSizes.requestBlockLeast),
      maxHeight: min(content.height, ThemeSizes.requestCodeLimit)
    )
    .onGeometryChange(for: CGFloat.self) { geometry in
      geometry.size.height
    } action: { height in
      visibleHeight = height
      report()
    }
    .modifier(CodeBlock())
  }

  static func attributed(_ description: RequestDescription) -> AttributedString {
    description.parts.reduce(into: AttributedString()) { text, part in
      var attributed = AttributedString(
        part.kind == .marked ? Self.isolated(part.text) : part.text
      )
      switch part.kind {
      case .plain:
        break
      case .escaped:
        attributed.foregroundColor = ThemeColors.textSecondary
        attributed.backgroundColor = ThemeColors.escapedFill
      case .marked:
        attributed.underlineStyle = .single
      }
      text.append(attributed)
    }
  }

  static func isolated(_ text: String) -> String {
    "\u{2068}\(text)\u{2069}"
  }

  private nonisolated static let space = "description"

  private func report() {
    guard visibleHeight > 0, content.height > 0 else { return }
    measure(content.height, visibleHeight, content.maxY)
  }
}
