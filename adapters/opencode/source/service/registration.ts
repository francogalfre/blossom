import { lstatSync, readFileSync } from "node:fs";
import { homedir, userInfo } from "node:os";
import { join } from "node:path";
import { isRecord } from "@blossom/adapter";

export interface Endpoint {
  url: URL;
  authorization: string | undefined;
}

const largestRegistrationInBytes = 64 * 1024;
const userOfTheService = "opencode";
const loopbackHosts = new Set(["127.0.0.1", "localhost", "[::1]"]);

export function registrationPathOf(environment: Record<string, string | undefined>): string {
  const stateFolder = environment.XDG_STATE_HOME || join(homedir(), ".local", "state");
  return join(stateFolder, "opencode", "service.json");
}

export function readRegistration(path: string): Endpoint | undefined {
  const status = lstatSync(path, { throwIfNoEntry: false });
  if (
    status === undefined ||
    !status.isFile() ||
    status.uid !== userInfo().uid ||
    status.size > largestRegistrationInBytes
  ) {
    return undefined;
  }
  try {
    return endpointOf(JSON.parse(readFileSync(path, "utf8")));
  } catch {
    return undefined;
  }
}

function endpointOf(registration: unknown): Endpoint | undefined {
  if (!isRecord(registration) || typeof registration.url !== "string") {
    return undefined;
  }
  const url = URL.parse(registration.url);
  if (
    url === null ||
    url.protocol !== "http:" ||
    !loopbackHosts.has(url.hostname) ||
    url.username !== "" ||
    url.password !== "" ||
    url.pathname !== "/" ||
    url.search !== "" ||
    url.hash !== ""
  ) {
    return undefined;
  }
  const password = registration.password;
  if (password !== undefined && typeof password !== "string") {
    return undefined;
  }
  return {
    url,
    authorization:
      password === undefined
        ? undefined
        : `Basic ${Buffer.from(`${userOfTheService}:${password}`).toString("base64")}`,
  };
}
