import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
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
const permissionsOfOthers = 0o077;
const signalThatIsNeverSent = 0;

export function registrationPathOf(environment: Record<string, string | undefined>): string {
  const stateFolder = environment.XDG_STATE_HOME || join(homedir(), ".local", "state");
  return join(stateFolder, "opencode", "service.json");
}

export function readRegistration(path: string): Endpoint | undefined {
  const text = textOfAFileOfTheUser(path);
  if (text === undefined) {
    return undefined;
  }
  try {
    return endpointOf(JSON.parse(text));
  } catch {
    return undefined;
  }
}

function textOfAFileOfTheUser(path: string): string | undefined {
  let descriptor: number;
  try {
    descriptor = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  } catch {
    return undefined;
  }
  try {
    const status = fstatSync(descriptor);
    if (
      !status.isFile() ||
      status.uid !== userInfo().uid ||
      (status.mode & permissionsOfOthers) !== 0 ||
      status.size > largestRegistrationInBytes
    ) {
      return undefined;
    }
    const buffer = Buffer.alloc(largestRegistrationInBytes + 1);
    const length = readSync(descriptor, buffer, 0, buffer.length, 0);
    return length > largestRegistrationInBytes ? undefined : buffer.toString("utf8", 0, length);
  } finally {
    closeSync(descriptor);
  }
}

function endpointOf(registration: unknown): Endpoint | undefined {
  if (
    !isRecord(registration) ||
    typeof registration.url !== "string" ||
    typeof registration.pid !== "number" ||
    !Number.isSafeInteger(registration.pid) ||
    registration.pid <= 0 ||
    !isAProcessOfTheUser(registration.pid)
  ) {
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

function isAProcessOfTheUser(processIdentifier: number): boolean {
  try {
    process.kill(processIdentifier, signalThatIsNeverSent);
    return true;
  } catch {
    return false;
  }
}
