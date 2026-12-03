import Testing

@testable import Bridge

struct SnapshotStreamTests {
  private static let preferences = Preferences(
    opensAtLogin: false,
    screen: .builtIn,
    hidesInFullScreen: true,
    countsAppsThatFillTheScreen: false,
    hidesUntilNeeded: false,
    scheme: .system,
    accent: .bloom,
    playsNeedsYouSound: true,
    playsFailedSound: true,
    playsDoneSound: false,
    playsHaptics: true,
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
  )

  @Test func aSnapshotEqualToTheLastOneIsNotStreamed() async {
    let (stream, continuation) = AsyncStream.makeStream(of: Snapshot.self)
    let observer = StreamingObserver(continuation: continuation)
    let idle = snapshot(in: .idle)
    let hidden = snapshot(in: .hidden)

    observer.stateChanged(snapshot: idle)
    observer.stateChanged(snapshot: idle)
    observer.stateChanged(snapshot: hidden)
    observer.stateChanged(snapshot: hidden)
    observer.stateChanged(snapshot: idle)
    continuation.finish()

    var streamed: [Mode] = []
    for await snapshot in stream {
      streamed.append(snapshot.mode)
    }
    #expect(streamed == [.idle, .hidden, .idle])
  }

  private func snapshot(in mode: Mode) -> Snapshot {
    Snapshot(
      mode: mode,
      ear: Ear(tiles: [], overflowCount: 0, badge: nil),
      cue: nil,
      tap: nil,
      preferences: Self.preferences,
      adapters: [],
      hasUnsavedConfiguration: false,
      catalog: PluginCatalog(status: .closed, entries: [], failure: nil, adding: nil),
      adapterCatalog: AdapterCatalog(installed: [], available: [], installing: nil, failure: nil),
      repositories: .closed
    )
  }
}
