interface Waiting {
  due: number;
  callback: () => void;
}

export class Clock {
  #now = 0;
  readonly #waiting = new Set<Waiting>();

  readonly runAfter = (milliseconds: number, callback: () => void): (() => void) => {
    const waiting = { due: this.#now + milliseconds, callback };
    this.#waiting.add(waiting);
    return () => {
      this.#waiting.delete(waiting);
    };
  };

  advance(milliseconds: number): void {
    this.#now += milliseconds;
    for (const waiting of this.#waiting) {
      if (waiting.due <= this.#now && this.#waiting.delete(waiting)) {
        waiting.callback();
      }
    }
  }
}
