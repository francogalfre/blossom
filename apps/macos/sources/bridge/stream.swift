extension Core {
  public func snapshots() -> AsyncStream<Snapshot> {
    AsyncStream(bufferingPolicy: .bufferingNewest(1)) { continuation in
      subscribe(observer: StreamingObserver(continuation: continuation))
    }
  }
}

private final class StreamingObserver: StateObserver {
  private let continuation: AsyncStream<Snapshot>.Continuation

  init(continuation: AsyncStream<Snapshot>.Continuation) {
    self.continuation = continuation
  }

  func stateChanged(snapshot: Snapshot) {
    continuation.yield(snapshot)
  }
}
