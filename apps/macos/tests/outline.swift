import CoreGraphics
import Testing

@testable import Presentation

struct LogoOutlineTests {
  private static let ringWithADot =
    "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 4a6 6 0 0 1 0 12 6 6 0 0 1 0-12zm0 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6z"

  @Test func aSquareIsDrawnWhereItsPathDataSays() throws {
    let outline = try #require(LogoOutline(pathData: "M2 2h20v20H2z"))

    #expect(outline.path.boundingRect == CGRect(x: 2, y: 2, width: 20, height: 20))
    #expect(outline.path.contains(CGPoint(x: 12, y: 12)))
    #expect(!outline.path.contains(CGPoint(x: 1, y: 12)))
  }

  @Test func relativeAndAbsoluteCommandsDrawTheSameShape() throws {
    let absolute = try #require(LogoOutline(pathData: "M4 4L20 4L20 20L4 20Z"))
    let relative = try #require(LogoOutline(pathData: "m4 4 16 0 0 16-16 0z"))

    #expect(absolute.path.boundingRect == relative.path.boundingRect)
    #expect(relative.path.contains(CGPoint(x: 19, y: 19)))
  }

  @Test func arcsAreDrawnAndHolesStayHoles() throws {
    let outline = try #require(LogoOutline(pathData: Self.ringWithADot))
    let bounds = outline.path.boundingRect

    #expect(abs(bounds.minX - 2) < 0.01 && abs(bounds.maxX - 22) < 0.01)
    #expect(abs(bounds.minY - 2) < 0.01 && abs(bounds.maxY - 22) < 0.01)
    #expect(outline.path.contains(CGPoint(x: 12, y: 12)))
    #expect(outline.path.contains(CGPoint(x: 12, y: 4)))
    #expect(!outline.path.contains(CGPoint(x: 12, y: 7.5)))
    #expect(!outline.path.contains(CGPoint(x: 3, y: 3)))
  }

  @Test func curvesAndTheirShortFormsAreDrawn() throws {
    let outline = try #require(
      LogoOutline(pathData: "M2 12C2 6 6 2 12 2s10 4 10 10q0 10-10 10t-10-10z")
    )

    #expect(outline.path.contains(CGPoint(x: 12, y: 12)))
    #expect(!outline.path.contains(CGPoint(x: 2.5, y: 2.5)))
  }

  @Test func everythingTheCheckOfTheCoreAcceptsIsRead() {
    let accepted = [
      "M0 0L24 24L0 24z",
      "m1 2 3 4 5 0z",
      "M8.144 19.182a1.445 1.445 0 00-1.237-.868l-1.615-4.976z",
      "M1e1-2.5E-1.5.5h3v3t1 1q1 1 2 2s1 1 2 2c1 1 2 2 3 3Z",
      " M 0,0 \n L 9,9 0 9 ",
      "M0,0 1 , 1,2,0",
      "M0 0a1 1 0 0,1,1,1z",
      "M0 0h5v5zM9 9h5v5z",
      "M+1 +1L5. 1.5 1 5z",
    ]

    for pathData in accepted {
      #expect(LogoOutline(pathData: pathData) != nil, "\(pathData)")
    }
  }

  @Test func textThatIsNotPathDataIsNoOutline() {
    let refused = [
      "", " ", "L0 0", "0 0", "M0", "M0 0 1", "M0 0L", "M0 0z1 1", "M0 0a1 1 0 2 0 1 1",
      "M0 0 url(#shape)", "M0 0<script>", "M0 0L1e 0", "M0 0L- 0", "M0 0L1e999 5 5 0",
    ]

    for pathData in refused {
      #expect(LogoOutline(pathData: pathData) == nil, "\(pathData)")
    }
  }

  @Test func aShapeWithNothingInsideItsBoxIsNoOutline() {
    #expect(LogoOutline(pathData: "M0 0") == nil)
    #expect(LogoOutline(pathData: "M0 12h24") == nil)
    #expect(LogoOutline(pathData: "M30 30h10v10h-10z") == nil)
    #expect(LogoOutline(pathData: "M-9 -9h10v10h-10z") != nil)
  }
}
