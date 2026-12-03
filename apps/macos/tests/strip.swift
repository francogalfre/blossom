import AppKit
import Bridge
import SwiftUI
import Testing

@testable import Presentation

@MainActor
struct StripTests {
  private static let tile = Tile(
    identifier: "aurora",
    displayName: "Aurora Code",
    initials: "AC",
    background: TileColor(red: 200, green: 60, blue: 60),
    foreground: TileColor(red: 255, green: 255, blue: 255),
    logo: nil
  )
  private let notch = CGSize(width: 185, height: 32)
  private let scale: CGFloat = 2

  @Test func theStackEndsAtTheMarginOfTheCommandBar() {
    let bar = CommandBar(query: "", groups: [])

    #expect(trailingMargin(in: .command(bar: bar)) == ThemeSpacing.panelEdge)
  }

  @Test func theStackEndsAtTheMarginOfAPanel() {
    let peek = Peek(
      listing: .agents(groups: []), sessionCount: 0, renaming: nil, hasOpenedByItself: false)

    #expect(trailingMargin(in: .panel(panel: .peek(peek: peek))) == ThemeSpacing.panelEdge)
  }

  @Test func theStackStaysBesideTheNotchInTheEar() {
    #expect(trailingMargin(in: .idle) == ThemeSpacing.earTrailing)
  }

  @Test(arguments: [CGFloat(185), CGFloat(190)])
  func everyCaptionOfTheIntroductionIsDrawnWholeBesideTheNotch(notchWidth: CGFloat) {
    let shortcut = Shortcut(
      key: "Space", holdsCommand: false, holdsControl: false, holdsOption: true, holdsShift: false)
    for (step, position) in [(IntroductionStep.welcome, 1), (.agents, 2), (.keyboard, 3)] {
      let introduction = Introduction(
        step: step, position: UInt32(position), count: 3, agents: [], chosen: [Self.tile],
        shortcut: shortcut)
      let model = NotchModel(
        isArmed: { _ in false },
        canAnswer: { _ in false },
        canBeChosen: { _ in false },
        send: { _ in },
        report: { _ in },
        play: { _ in },
        showSettings: {},
        bringOwnAgent: {},
        useAnotherShortcut: {},
        terminate: {}
      )
      model.notchSize = CGSize(width: notchWidth, height: notch.height)
      model.show(snapshot(in: .panel(panel: .introduction(introduction: introduction))))
      let caption = ImageRenderer(
        content: Text(verbatim: IntroductionView.caption(of: introduction))
          .font(ThemeTypography.caption)
          .fixedSize()
      )
      let width = model.shapeWidth ?? 0
      let room = (width - notchWidth) / 2 - ThemeSpacing.panelEdge

      #expect((caption.nsImage?.size.width ?? .infinity) <= room, "\(step)")
      #expect(width >= ThemeSizes.panelWidth)
      #expect(width <= ThemeSizes.canvas.width)
    }
  }

  private func trailingMargin(in mode: Mode) -> CGFloat? {
    let model = NotchModel(
      isArmed: { _ in false },
      canAnswer: { _ in false },
      canBeChosen: { _ in false },
      send: { _ in },
      report: { _ in },
      play: { _ in },
      showSettings: {},
      bringOwnAgent: {},
      useAnotherShortcut: {},
      terminate: {}
    )
    model.notchSize = notch
    model.show(snapshot(in: mode))
    let shell = ShellView(model: model) { _ in
    } onToastRegionChange: { _ in
    }
    let renderer = ImageRenderer(content: shell)
    renderer.proposedSize = ProposedViewSize(ThemeSizes.canvas)
    renderer.scale = scale
    guard let image = renderer.cgImage else { return nil }
    let bitmap = NSBitmapImageRep(cgImage: image)
    let row = Int(notch.height / 2 * scale)
    let columns = (bitmap.pixelsWide / 2)..<bitmap.pixelsWide
    let covered = columns.filter { (bitmap.colorAt(x: $0, y: row)?.alphaComponent ?? 0) > 0.5 }
    let drawn = covered.filter { column in
      guard let color = bitmap.colorAt(x: column, y: row) else { return false }
      return max(color.redComponent, color.greenComponent, color.blueComponent) > 0.5
    }
    guard let edge = covered.max(), let stack = drawn.max() else { return nil }
    return (CGFloat(edge - stack) / scale).rounded()
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [Self.tile], overflowCount: 0, badge: .needsYou),
      cue: nil,
      tap: nil,
      preferences: Preferences(
        opensAtLogin: false,
        screen: .builtIn,
        hidesInFullScreen: false,
        countsAppsThatFillTheScreen: false,
        hidesUntilNeeded: false,
        scheme: .system,
        accent: .bloom,
        playsNeedsYouSound: false,
        playsFailedSound: false,
        playsDoneSound: false,
        playsHaptics: false,
        doneThreshold: .any,
        limitThreshold: .off,
        asksCommandLinesForLimits: false,
        commandShortcut: Shortcut(
          key: "Space",
          holdsCommand: false,
          holdsControl: false,
          holdsOption: true,
          holdsShift: false
        ),
        checksForUpdates: false,
        showsWhatRequestsWouldDo: true,
        showsWhatSessionsChanged: true,
        peekGrouping: .agent
      ),
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
