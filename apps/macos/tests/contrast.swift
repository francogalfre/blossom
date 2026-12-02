import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct IncreasedContrastTests {
  private static let text = 4.5
  private static let border = 3.0

  @Test func withStandardContrastTheTokensKeepTheirValues() {
    let dark = environment(.dark, .standard)
    let light = environment(.light, .standard)

    #expect(ThemeColors.textTertiary.resolve(in: dark) == Color(hexadecimal: 0x7D7D85))
    #expect(ThemeColors.hairline.resolve(in: dark) == Color.white.opacity(0.10))
    #expect(ThemeColors.failedChipBorder.resolve(in: dark) == ThemeColors.failed.opacity(0.5))
    #expect(color(ThemeWindowColors.textTertiary, in: light) == color(0x6F6F76, in: light))
    #expect(
      color(ThemeWindowColors.border, in: dark) == Color.white.opacity(0.10).resolve(in: dark))
  }

  @Test func tertiaryTextOnTheNotchPassesWithIncreasedContrast() {
    let increased = environment(.dark, .increased)
    for surface in notchSurfaces(in: increased) {
      let tertiary = ThemeColors.textTertiary.resolve(in: increased).resolve(in: increased)
      #expect(ratio(tertiary, over: surface) >= Self.text)
    }
  }

  @Test func bordersOnTheNotchPassWithIncreasedContrast() {
    let increased = environment(.dark, .increased)
    let borders = [
      ThemeColors.hairline,
      ThemeColors.keycapBorder,
      ThemeColors.needsYouChipBorder,
      ThemeColors.failedChipBorder,
      ThemeColors.doneChipBorder,
    ]
    for surface in notchSurfaces(in: increased) {
      for border in borders {
        let drawn = border.resolve(in: increased).resolve(in: increased)
        #expect(ratio(drawn, over: surface) >= Self.border)
      }
    }
    let primary = ThemeColors.primaryFill.resolve(in: increased)
    let onPrimary = ThemeColors.keycapBorderOnPrimary.resolve(in: increased).resolve(in: increased)
    #expect(ratio(onPrimary, over: primary) >= Self.border)
  }

  @Test(arguments: [ColorScheme.dark, .light])
  func tertiaryTextAndBordersOfTheWindowsPassWithIncreasedContrast(scheme: ColorScheme) {
    let increased = environment(scheme, .increased)
    let borders = [
      ThemeWindowColors.border,
      ThemeWindowColors.rowSeparator,
      ThemeWindowColors.keycapBorder,
    ]
    for surface in windowSurfaces(in: increased) {
      #expect(
        ratio(color(ThemeWindowColors.textTertiary, in: increased), over: surface) >= Self.text)
      for border in borders {
        #expect(ratio(color(border, in: increased), over: surface) >= Self.border)
      }
    }
  }

  @Test(arguments: [ColorScheme.dark, .light])
  func increasedContrastNeverWeakensAToken(scheme: ColorScheme) {
    let standard = environment(scheme, .standard)
    let increased = environment(scheme, .increased)
    let tokens = [
      ThemeWindowColors.textTertiary,
      ThemeWindowColors.border,
      ThemeWindowColors.rowSeparator,
      ThemeWindowColors.keycapBorder,
    ]
    for surface in windowSurfaces(in: standard) {
      for token in tokens {
        #expect(
          ratio(color(token, in: increased), over: surface)
            > ratio(color(token, in: standard), over: surface)
        )
      }
    }
  }

  private func environment(
    _ scheme: ColorScheme,
    _ contrast: ColorSchemeContrast
  ) -> EnvironmentValues {
    var environment = EnvironmentValues()
    environment.colorScheme = scheme
    environment._colorSchemeContrast = contrast
    return environment
  }

  private func color(
    _ token: ContrastColor<AdaptiveColor>,
    in environment: EnvironmentValues
  ) -> Color.Resolved {
    token.resolve(in: environment).resolve(in: environment).resolve(in: environment)
  }

  private func color(_ value: UInt32, in environment: EnvironmentValues) -> Color.Resolved {
    Color(hexadecimal: value).resolve(in: environment)
  }

  private func notchSurfaces(in environment: EnvironmentValues) -> [Color.Resolved] {
    let notch = ThemeColors.notch.resolve(in: environment)
    return [notch, composed(ThemeColors.raised.resolve(in: environment), over: notch)]
  }

  private func windowSurfaces(in environment: EnvironmentValues) -> [Color.Resolved] {
    let window = ThemeWindowColors.window.resolve(in: environment).resolve(in: environment)
    let sidebar = ThemeWindowColors.sidebar.resolve(in: environment).resolve(in: environment)
    let container = composed(
      ThemeWindowColors.container.resolve(in: environment).resolve(in: environment),
      over: window
    )
    let control = composed(
      ThemeWindowColors.controlFill.resolve(in: environment).resolve(in: environment),
      over: container
    )
    return [window, sidebar, container, control]
  }

  private func composed(_ top: Color.Resolved, over bottom: Color.Resolved) -> Color.Resolved {
    let alpha = top.opacity
    return Color.Resolved(
      red: top.red * alpha + bottom.red * (1 - alpha),
      green: top.green * alpha + bottom.green * (1 - alpha),
      blue: top.blue * alpha + bottom.blue * (1 - alpha)
    )
  }

  private func ratio(_ top: Color.Resolved, over surface: Color.Resolved) -> Double {
    let lighter = max(luminance(composed(top, over: surface)), luminance(surface))
    let darker = min(luminance(composed(top, over: surface)), luminance(surface))
    return (lighter + 0.05) / (darker + 0.05)
  }

  private func luminance(_ color: Color.Resolved) -> Double {
    0.2126 * linear(color.red) + 0.7152 * linear(color.green) + 0.0722 * linear(color.blue)
  }

  private func linear(_ channel: Float) -> Double {
    let value = Double(channel)
    return value <= 0.04045 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
  }
}
