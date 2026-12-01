import Foundation
import SwiftUI
import Testing

@testable import Presentation

struct LogoOutlineTests {
  @Test func aSquareIsDrawnWhereItsPathDataSays() throws {
    let outline = try #require(LogoOutline(pathData: "M2 2h20v20H2z"))

    #expect(outline.path.boundingRect == CGRect(x: 2, y: 2, width: 20, height: 20))
    #expect(outline.path.contains(CGPoint(x: 12, y: 12)))
    #expect(!outline.path.contains(CGPoint(x: 1, y: 12)))
  }

  @Test func relativeCommandsDrawWhatAbsoluteOnesDraw() throws {
    let relative = try #require(LogoOutline(pathData: "m4 4 16 0 0 16-16 0zm2 2h4v4h-4z"))
    let absolute = try #require(LogoOutline(pathData: "M4 4L20 4L20 20L4 20ZM6 6H10V10H6Z"))

    #expect(relative.path == absolute.path)
  }

  @Test func aSmallArcTurnsTheWayItsSweepSays() throws {
    let turningRight = try #require(LogoOutline(pathData: "M2 12a10 10 0 0 1 10-10L12 12z"))
    let turningLeft = try #require(LogoOutline(pathData: "M2 12a10 10 0 0 0 10-10L12 12z"))

    #expect(turningRight.path.contains(CGPoint(x: 7, y: 7)))
    #expect(!turningLeft.path.contains(CGPoint(x: 7, y: 7)))
    #expect(turningLeft.path.contains(CGPoint(x: 10.5, y: 10.5)))
  }

  @Test func aLargeArcTakesTheLongWayRound() throws {
    let outline = try #require(LogoOutline(pathData: "M2 12a10 10 0 1 1 10-10L12 12z"))
    let bounds = outline.path.boundingRect

    #expect(abs(bounds.minX + 8) < 0.01 && abs(bounds.minY + 8) < 0.01)
    #expect(outline.path.contains(CGPoint(x: -3, y: -3)))
    #expect(outline.path.contains(CGPoint(x: 2, y: 2)))
  }

  @Test func anEllipseIsTurnedByItsRotationInDegrees() throws {
    let outline = try #require(
      LogoOutline(pathData: "M12 4a8 4 90 1 0 0 16 8 4 90 1 0 0-16z")
    )
    let bounds = outline.path.boundingRect

    #expect(abs(bounds.minX - 8) < 0.01 && abs(bounds.maxX - 16) < 0.01)
    #expect(abs(bounds.minY - 4) < 0.01 && abs(bounds.maxY - 20) < 0.01)
  }

  @Test func anEllipseLeansTheWayItsRotationSays() throws {
    let outline = try #require(
      LogoOutline(pathData: "M5.072 8a8 4 30 1 0 13.856 8 8 4 30 1 0-13.856-8z")
    )

    #expect(outline.path.contains(CGPoint(x: 17.196, y: 15)))
    #expect(!outline.path.contains(CGPoint(x: 17.196, y: 9)))
  }

  @Test func aRadiusCountsWithoutItsSign() throws {
    let negative = try #require(LogoOutline(pathData: "M2 12a-10-10 0 0 1 10-10L12 12z"))
    let positive = try #require(LogoOutline(pathData: "M2 12a10 10 0 0 1 10-10L12 12z"))

    #expect(negative.path == positive.path)
  }

  @Test func radiiTooSmallForTheirArcGrowUntilTheyReach() throws {
    let outline = try #require(LogoOutline(pathData: "M2 12a1 1 0 0 1 20 0z"))
    let bounds = outline.path.boundingRect

    #expect(abs(bounds.minY - 2) < 0.01 && abs(bounds.maxY - 12) < 0.01)
    #expect(outline.path.contains(CGPoint(x: 12, y: 6)))
  }

  @Test func anArcWithoutARadiusIsALine() throws {
    let outline = try #require(LogoOutline(pathData: "M2 2a0 5 0 0 1 20 0v20h-20z"))

    #expect(outline.path.boundingRect == CGRect(x: 2, y: 2, width: 20, height: 20))
    #expect(outline.path.contains(CGPoint(x: 12, y: 12)))
  }

  @Test func holesStayHoles() throws {
    let ring = try #require(
      LogoOutline(
        pathData: "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 0 1 0 12 6 6 0 0 1 0-12z")
    )

    #expect(ring.path.contains(CGPoint(x: 12, y: 4)))
    #expect(!ring.path.contains(CGPoint(x: 12, y: 12)))
  }

  @Test func aShortCurveMirrorsTheControlOfTheCurveBeforeIt() throws {
    let short = try #require(
      LogoOutline(pathData: "M2 12C2 6 6 2 12 2S22 6 22 12Q22 22 12 22T2 12z")
    )
    let whole = try #require(
      LogoOutline(pathData: "M2 12C2 6 6 2 12 2C18 2 22 6 22 12Q22 22 12 22Q2 22 2 12z")
    )

    #expect(short.path == whole.path)
  }

  @Test func aShortCurveAfterAnotherCommandStartsFromThePoint() throws {
    let short = try #require(
      LogoOutline(pathData: "M2 12C2 6 6 2 12 2L16 2S22 6 22 12Q22 22 12 22L8 22T2 12z")
    )
    let whole = try #require(
      LogoOutline(pathData: "M2 12C2 6 6 2 12 2L16 2C16 2 22 6 22 12Q22 22 12 22L8 22Q8 22 2 12z")
    )

    #expect(short.path == whole.path)
  }

  @Test func aShortCurveMirrorsOnlyACurveOfItsOwnKind() throws {
    let short = try #require(
      LogoOutline(pathData: "M2 12Q7 2 12 12S22 2 22 12T12 22T2 12z")
    )
    let whole = try #require(
      LogoOutline(pathData: "M2 12Q7 2 12 12C12 12 22 2 22 12Q22 12 12 22Q2 32 2 12z")
    )

    #expect(short.path == whole.path)
  }

  @Test func whiteSpaceOfEveryKindSeparates() throws {
    let spaced = try #require(LogoOutline(pathData: " M 0,0 \n L 9,9\t0 9 \r\n z \u{c}"))
    let tight = try #require(LogoOutline(pathData: "M0 0L9 9L0 9z"))

    #expect(spaced.path == tight.path)
  }

  @Test func afterAClosedShapeDrawingGoesOnFromItsStart() throws {
    let implied = try #require(LogoOutline(pathData: "M4 4h8v8zl-2 6h8z"))
    let written = try #require(LogoOutline(pathData: "M4 4H12V12ZM4 4L2 10H10Z"))

    #expect(implied.path == written.path)
  }

  @Test func everythingTheCheckOfTheCoreAcceptsIsRead() throws {
    let accepted = try String(
      contentsOf: URL(filePath: #filePath)
        .deletingLastPathComponent()
        .appending(path: "../../../crates/domain/src/logo/accepted.txt"),
      encoding: .utf8
    )

    for pathData in accepted.split(separator: "\n") {
      #expect(LogoOutline(pathData: String(pathData)) != nil, "\(pathData)")
    }
  }

  @Test func textThatIsNotPathDataIsNoOutline() {
    let refused = [
      "", " ", "L0 0h5v5z", "0 0h5v5z", "M0", "M0 0h5l5 1 2", "M0 0h5v5L", "M0 0h5v5z1 1",
      "M0 0a1 1 0 2 0 1 1h5v5z", "M0 0h5v5z url(#shape)", "M0 0h5v5z<script>", "M0 0L1e 0h5v5z",
      "M0 0L- 0h5v5z", "M0 0L1e999 5 5 0z", "M0 0h5v5zX", "M0 0h5v5z\u{e9}",
    ]

    for pathData in refused {
      #expect(LogoOutline(pathData: pathData) == nil, "\(pathData)")
    }
  }

  @Test func numbersTooSmallForAnArcNeverReachTheShape() throws {
    let tinyArcs = [
      "M0 0a1 1 0 0 1 1e-200 0h5v5z",
      "M0 0L1.7763568e-15 5a1 1 0 0 1 1.7763568e-15 1e-200h5v5z",
      "M0 0a1e-300 1e-300 0 0 1 5 5v5z",
      "M0 0a1e6 1e-300 0 0 1 5 5v5z",
    ]

    for pathData in tinyArcs {
      let outline = try #require(LogoOutline(pathData: pathData))
      var coordinates: [CGFloat] = []
      func collect(_ element: Path.Element) {
        switch element {
        case .move(let point), .line(let point):
          coordinates += [point.x, point.y]
        case .quadCurve(let point, let control):
          coordinates += [point.x, point.y, control.x, control.y]
        case .curve(let point, let first, let second):
          coordinates += [point.x, point.y, first.x, first.y, second.x, second.y]
        case .closeSubpath:
          break
        }
      }
      outline.path.forEach(collect)
      let areFinite = coordinates.allSatisfy { $0.isFinite }
      #expect(areFinite, "\(pathData)")
    }
  }

  @Test func theBoxOfAShapeIsLaidOverTheRectangleItIsGiven() throws {
    let outline = try #require(LogoOutline(pathData: "M0 0h24v24H0zM6 6v12h12V6z"))
    let rectangle = CGRect(x: 10, y: 20, width: 12, height: 6)

    let path = LogoShape(outline: outline).path(in: rectangle)

    #expect(path.boundingRect == rectangle)
    #expect(path.contains(CGPoint(x: 11, y: 21)))
    #expect(!path.contains(CGPoint(x: 16, y: 23)))
  }
}
