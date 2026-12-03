import type { OpencodeSessions } from "../acting/sessions.ts";
import type { SessionTracker } from "../session/tracker.ts";
import { ServiceClient } from "./client.ts";
import { readServiceEvent, typesOfTheEventsRead } from "./payload.ts";
import { readRegistration } from "./registration.ts";

export interface Watching {
  registrationPath: string;
  millisecondsBetweenAttempts: number;
  track: (client: ServiceClient) => SessionTracker;
  sessions: OpencodeSessions;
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
      const observe = (value: unknown): Promise<void> => {
        const event = readServiceEvent(value);
        return event === undefined
          ? Promise.resolve()
          : tracker
              .observe(event)
              .catch((error: unknown) => {
                report(`an event could not be handled. ${String(error)}`);
              })
              .finally(() => watching.sessions.observe(event));
      };
      try {
        const events = await client.subscribe(typesOfTheEventsRead, stopped);
        watching.sessions.connect({ client, tracker });
        for (const sessionIdentifier of await client.activeSessions()) {
          await observe({
            type: "session.execution.started",
            data: { sessionID: sessionIdentifier },
          });
        }
        for await (const value of events) {
          await observe(value);
        }
      } catch (error) {
        if (!stopped.aborted) {
          report(`the stream of the service ended. ${String(error)}`);
        }
      } finally {
        watching.sessions.disconnect();
        tracker.forgetEverything();
      }
    }
    await Bun.sleep(watching.millisecondsBetweenAttempts);
  }
}
