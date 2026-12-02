import CoreGraphics
import SwiftUI
import Testing

@testable import Presentation

struct ContourShapeTests {
  private let notch = CGSize(width: 185, height: 32)
  private let fractions = (0...20).map { CGFloat($0) / 20 }

  @Test func aPanelClosingIntoTheEarKeepsItsBodyWholeBelowTheNotch() {
    let panel = CGRect(x: -97.5, y: 0, width: 380, height: 300)
    let ear = CGRect(x: 0, y: 0, width: 245, height: notch.height)

    for fraction in fractions {
      let rect = interpolate(panel, ear, at: fraction)
      let path = shape(from: .panel, to: .ear, at: fraction).path(in: rect)
      let radius = ShellForm.panel.radius
      guard rect.height > notch.height + radius * 2 else { continue }

      #expect(path.contains(CGPoint(x: rect.minX + radius, y: rect.maxY - radius)))
      #expect(path.contains(CGPoint(x: rect.midX, y: notch.height + 1)))
    }
  }

  @Test func theMenuClosingIntoTheEarLeavesTheNotchUncovered() {
    let menu = CGRect(x: 0, y: 0, width: notch.width + ThemeSizes.menuWidth, height: 200)
    let ear = CGRect(x: 0, y: 0, width: 245, height: notch.height)

    for fraction in fractions {
      let rect = interpolate(menu, ear, at: fraction)
      let path = shape(from: .menu, to: .ear, at: fraction).path(in: rect)
      guard rect.height > notch.height + 1 else { continue }

      #expect(!path.contains(CGPoint(x: notch.width / 2, y: notch.height + 1)))
    }
  }

  @Test func theMenuClosingIntoTheEarLeavesTheNotchUncoveredWhileItsHeightLeads() {
    let menu = CGRect(x: 0, y: 0, width: notch.width + ThemeSizes.menuWidth, height: 200)
    let ear = CGRect(x: 0, y: 0, width: 245, height: notch.height)

    for widthFraction in fractions {
      for heightFraction in fractions where heightFraction >= widthFraction {
        let rect = interpolate(menu, ear, across: widthFraction, down: heightFraction)
        let path = shape(from: .menu, to: .ear, at: heightFraction).path(in: rect)
        guard rect.height > notch.height + 1 else { continue }

        #expect(!path.contains(CGPoint(x: notch.width / 2, y: notch.height + 1)))
        #expect(
          path.contains(CGPoint(x: rect.maxX - 2 * ShellForm.menu.radius, y: notch.height + 1)))
      }
    }
  }

  @Test func aPanelClosingIntoTheEarKeepsItsBodyWholeWhileItsHeightLeads() {
    let panel = CGRect(x: -97.5, y: 0, width: 380, height: 300)
    let ear = CGRect(x: 0, y: 0, width: 245, height: notch.height)
    let radius = ShellForm.panel.radius

    for widthFraction in fractions {
      for heightFraction in fractions where heightFraction >= widthFraction {
        let rect = interpolate(panel, ear, across: widthFraction, down: heightFraction)
        let path = shape(from: .panel, to: .ear, at: heightFraction).path(in: rect)
        guard rect.height > notch.height + radius * 2 else { continue }

        #expect(path.contains(CGPoint(x: rect.minX + radius, y: rect.maxY - radius)))
        #expect(path.contains(CGPoint(x: rect.midX, y: notch.height + 1)))
      }
    }
  }

  @Test func theCutFollowsTheNotchWhenTheShapeReachesLeftOfIt() {
    let notchLeading: CGFloat = 60
    let rect = CGRect(
      x: 0, y: 0, width: notchLeading + notch.width + ThemeSizes.menuWidth, height: 200)
    let shape = ContourShape(
      radius: ShellForm.menu.radius,
      notch: notch,
      notchLeading: notchLeading,
      carvedDepth: ShellForm.menu.carvedDepth
    )
    let path = shape.path(in: rect)
    let below = notch.height + 1

    #expect(!path.contains(CGPoint(x: notchLeading + notch.width / 2, y: below)))
    #expect(!path.contains(CGPoint(x: notchLeading / 2, y: below)))
    #expect(
      path.contains(CGPoint(x: notchLeading + notch.width + ShellForm.menu.radius * 2, y: below)))
  }

  @Test func theFirstStripStaysWholeBetweenAnyTwoForms() {
    let forms: [ShellForm] = [.ear, .live, .menu, .toast, .panel, .command]
    let tall = CGRect(x: 0, y: 0, width: notch.width + ThemeSizes.menuWidth, height: 200)

    for from in forms {
      for to in forms {
        for fraction in fractions {
          let path = shape(from: from, to: to, at: fraction).path(in: tall)
          let radius = max(from.radius, to.radius)
          let strip = stride(from: tall.minX + radius, through: tall.maxX - radius, by: 1)

          #expect(strip.allSatisfy { path.contains(CGPoint(x: $0, y: notch.height / 2)) })
        }
      }
    }
  }

  private func shape(from: ShellForm, to: ShellForm, at fraction: CGFloat) -> ContourShape {
    var shape = ContourShape(
      radius: to.radius, notch: notch, notchLeading: 0, carvedDepth: to.carvedDepth)
    shape.animatableData = from.carvedDepth + (to.carvedDepth - from.carvedDepth) * fraction
    return shape
  }

  private func interpolate(_ start: CGRect, _ end: CGRect, at fraction: CGFloat) -> CGRect {
    interpolate(start, end, across: fraction, down: fraction)
  }

  private func interpolate(
    _ start: CGRect,
    _ end: CGRect,
    across widthFraction: CGFloat,
    down heightFraction: CGFloat
  ) -> CGRect {
    CGRect(
      x: start.minX + (end.minX - start.minX) * widthFraction,
      y: start.minY + (end.minY - start.minY) * heightFraction,
      width: start.width + (end.width - start.width) * widthFraction,
      height: start.height + (end.height - start.height) * heightFraction
    )
  }
}
