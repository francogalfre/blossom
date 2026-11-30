extension Core {
  public func ears() -> AsyncStream<Ear> {
    AsyncStream(bufferingPolicy: .bufferingNewest(1)) { continuation in
      subscribe(observer: StreamingObserver(continuation: continuation))
    }
  }
}

private final class StreamingObserver: StateObserver {
  private let continuation: AsyncStream<Ear>.Continuation

  init(continuation: AsyncStream<Ear>.Continuation) {
    self.continuation = continuation
  }

  func stateChanged(ear: Ear) {
    continuation.yield(ear)
  }
}
