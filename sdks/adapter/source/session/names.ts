import { homedir } from "node:os";
import { basename, isAbsolute, resolve } from "node:path";
import { type Repository, readRepository } from "../git/repository.ts";
import type { Host } from "../host.ts";
import type { SessionTerminal } from "../protocol/session.ts";
import { withEveryCharacterVisible } from "../text/visible.ts";

interface SessionPlace {
  folder?: string | undefined;
  promptTitle?: string | undefined;
  terminal?: SessionTerminal | undefined;
}

interface Naming {
  title: string | undefined;
  branch: string | undefined;
  project: string | undefined;
  context: string | undefined;
}

interface NamedSession {
  folder: string | undefined;
  promptTitle: string | undefined;
  repository: Repository | undefined;
  readAt: number | undefined;
  sent: Naming;
  placed: string | undefined;
}

const millisecondsBetweenReads = 5000;
const nothingSent: Naming = {
  title: undefined,
  branch: undefined,
  project: undefined,
  context: undefined,
};

export class SessionNames {
  readonly #host: Host;
  readonly #now: () => number;
  readonly #sessions = new Map<string, NamedSession>();

  constructor(host: Host, now: () => number = Date.now) {
    this.#host = host;
    this.#now = now;
  }

  observe(sessionId: string, place: SessionPlace = {}): void {
    const known = this.#sessions.get(sessionId);
    const session: NamedSession = {
      folder: known?.folder ?? usableFolder(place.folder),
      promptTitle: known?.promptTitle ?? place.promptTitle,
      repository: known?.repository,
      readAt: known?.readAt,
      sent: known?.sent ?? nothingSent,
      placed: known?.placed,
    };
    if (session.folder !== undefined && this.#isDueForARead(session.readAt)) {
      session.repository = readRepository(session.folder) ?? session.repository;
      session.readAt = this.#now();
    }
    session.sent = this.#sendChanges(sessionId, session.sent, namingOf(session));
    session.placed = this.#place(sessionId, session.placed, place.terminal);
    this.#sessions.set(sessionId, session);
  }

  forget(sessionId: string): void {
    this.#sessions.delete(sessionId);
  }

  #isDueForARead(readAt: number | undefined): boolean {
    return readAt === undefined || this.#now() - readAt >= millisecondsBetweenReads;
  }

  #place(
    sessionId: string,
    placed: string | undefined,
    terminal: SessionTerminal | undefined,
  ): string | undefined {
    if (terminal === undefined) {
      return placed;
    }
    const wanted = JSON.stringify(terminal);
    if (wanted !== placed) {
      this.#host.placeSession?.(sessionId, terminal);
    }
    return wanted;
  }

  #sendChanges(sessionId: string, sent: Naming, naming: Naming): Naming {
    const title = changed(sent.title, naming.title);
    const branch = changed(sent.branch, naming.branch);
    const project = changed(sent.project, naming.project);
    if (title !== undefined || branch !== undefined || project !== undefined) {
      this.#host.nameSession(sessionId, title, branch, project);
    }
    const context = changed(sent.context, naming.context);
    if (context !== undefined) {
      this.#host.reportContext(sessionId, [context]);
    }
    return {
      title: naming.title ?? sent.title,
      branch: naming.branch ?? sent.branch,
      project: naming.project ?? sent.project,
      context: naming.context ?? sent.context,
    };
  }
}

function namingOf({ folder, promptTitle, repository }: NamedSession): Naming {
  const folderName = folder === undefined ? undefined : withEveryCharacterVisible(basename(folder));
  if (repository !== undefined) {
    return {
      title: promptTitle ?? repository.branch,
      branch: promptTitle === undefined ? undefined : repository.branch,
      project: repository.name,
      context: promptTitle === undefined ? undefined : repository.branch,
    };
  }
  return {
    title: promptTitle ?? folderName,
    branch: undefined,
    project: promptTitle === undefined ? undefined : folderName,
    context: undefined,
  };
}

function changed(sent: string | undefined, wanted: string | undefined): string | undefined {
  return wanted !== undefined && wanted !== sent ? wanted : undefined;
}

function usableFolder(folder: string | undefined): string | undefined {
  if (folder === undefined || !isAbsolute(folder)) {
    return undefined;
  }
  const resolved = resolve(folder);
  return resolved === homedir() || basename(resolved) === "" ? undefined : resolved;
}
