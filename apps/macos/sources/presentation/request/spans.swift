import Bridge
import SwiftUI

enum PlanText {
  static func attributed(_ spans: [PlanSpan], font: Font, isHeading: Bool) -> AttributedString {
    spans.reduce(into: AttributedString()) { text, span in
      var attributed = AttributedString(span.text)
      attributed.font = self.font(of: span, base: font, isHeading: isHeading)
      if span.isCode {
        attributed.backgroundColor = ThemeColors.inlineCodeFill
      }
      if span.isStruck {
        attributed.strikethroughStyle = .single
      }
      if span.isLink {
        attributed.underlineStyle = .single
      }
      text.append(attributed)
    }
  }

  static func plain(_ spans: [PlanSpan]) -> String {
    spans.map(\.text).joined()
  }

  private static func font(of span: PlanSpan, base: Font, isHeading: Bool) -> Font {
    if span.isCode {
      return ThemeTypography.code
    }
    if isHeading {
      return base
    }
    switch (span.isStrong, span.isEmphasis) {
    case (true, true): return ThemeTypography.planStrongEmphasis
    case (true, false): return ThemeTypography.planStrong
    case (false, true): return ThemeTypography.planEmphasis
    case (false, false): return base
    }
  }
}
