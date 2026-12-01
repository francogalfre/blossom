import type { SessionTracker } from "../session/tracker.ts";
import { ServiceClient } from "./client.ts";
import { readServiceEvent, typesOfTheEventsRead } from "./payload.ts";
import { readRegistration } from "./registration.ts";

export interface Watching {
  registrationPath: string;
  millisecondsBetweenAttempts: number;
  track: (client: ServiceClient) => SessionTracker;
  report: (problem: string) => void;
}

export async function watchService(watching: Watching, stopped: AbortSignal): Promise<void> {
  let lastProblem = "";
  const report = (problem: string): void => {
    if (problem !== lastProblem) {
      lastProblem = problem;
      watching.report(problem);
    }
  };
  while (!stopped.aborted) {
    const endpoint = readRegistration(watching.registrationPath);
    if (endpoint !== undefined) {
      const client = new ServiceClient(endpoint);
      const tracker = watching.track(client);
      try {
        for await (const value of await client.subscribe(typesOfTheEventsRead, stopped)) {
          const event = readServiceEvent(value);
          if (event !== undefined) {
            await tracker.observe(event).catch((error: unknown) => {
              report(`an event could not be handled. ${String(error)}`);
            });
          }
        }
      } catch (error) {
        if (!stopped.aborted) {
          report(`the stream of the service ended. ${String(error)}`);
        }
      } finally {
        tracker.forgetEverything();
      }
    }
    await Bun.sleep(watching.millisecondsBetweenAttempts);
  }
}
