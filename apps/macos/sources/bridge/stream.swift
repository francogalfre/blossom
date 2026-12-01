import os

extension Core {
  public func snapshots() -> AsyncStream<Snapshot> {
    AsyncStream(bufferingPolicy: .bufferingNewest(1)) { continuation in
      subscribe(observer: StreamingObserver(continuation: continuation))
    }
  }
}

final class StreamingObserver: StateObserver {
  private let continuation: AsyncStream<Snapshot>.Continuation
  private let lastStreamedSnapshot = OSAllocatedUnfairLock<Snapshot?>(initialState: nil)

  init(continuation: AsyncStream<Snapshot>.Continuation) {
    self.continuation = continuation
  }

  func stateChanged(snapshot: Snapshot) {
    let isNew = lastStreamedSnapshot.withLock { lastStreamed in
      guard lastStreamed != snapshot else { return false }
      lastStreamed = snapshot
      return true
    }
    if isNew {
      continuation.yield(snapshot)
    }
  }
}
