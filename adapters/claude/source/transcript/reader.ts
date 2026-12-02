import { constants } from "node:fs";
import { type FileHandle, open, realpath } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, normalize } from "node:path";
import { withinTime } from "./deadline.ts";
import type { TranscriptEnd } from "./end.ts";
import { endOfTheMarkOfAnInterruption } from "./interruption.ts";

interface TranscriptLimits {
  projectsFolder: string;
  userIdentifier: number;
  largestEndInBytes: number;
  longestLookInMilliseconds: number;
}

const extensionOfATranscript = ".jsonl";
const sessionIdentifierOfClaudeCode = /^[0-9A-Za-z-]{1,128}$/;
const refusingALinkAnywhereInThePath = 0x20000000;
const flagsOfALook = constants.O_RDONLY | constants.O_NONBLOCK | refusingALinkAnywhereInThePath;

export class TranscriptReader {
  readonly #limits: TranscriptLimits;

  constructor(limits: TranscriptLimits) {
    this.#limits = limits;
  }

  look(
    sessionIdentifier: string,
    transcriptPath: string,
    sizeAtTheLastLook: number | undefined,
  ): Promise<TranscriptEnd | undefined> {
    const projectFolder = this.#projectFolderOf(sessionIdentifier, transcriptPath);
    if (projectFolder === undefined) {
      return Promise.resolve(undefined);
    }
    return withinTime(this.#limits.longestLookInMilliseconds, () =>
      this.#endOf(
        projectFolder,
        `${sessionIdentifier}${extensionOfATranscript}`,
        sizeAtTheLastLook,
      ),
    );
  }

  #projectFolderOf(sessionIdentifier: string, transcriptPath: string): string | undefined {
    const projectFolder = basename(dirname(transcriptPath));
    const isTheTranscriptOfTheSession =
      sessionIdentifierOfClaudeCode.test(sessionIdentifier) &&
      isAbsolute(transcriptPath) &&
      normalize(transcriptPath) === transcriptPath &&
      dirname(dirname(transcriptPath)) === this.#limits.projectsFolder &&
      basename(transcriptPath) === `${sessionIdentifier}${extensionOfATranscript}`;
    return isTheTranscriptOfTheSession ? projectFolder : undefined;
  }

  async #endOf(
    projectFolder: string,
    fileName: string,
    sizeAtTheLastLook: number | undefined,
  ): Promise<TranscriptEnd | undefined> {
    let file: FileHandle | undefined;
    try {
      const projectsFolder = await realpath(this.#limits.projectsFolder);
      file = await open(join(projectsFolder, projectFolder, fileName), flagsOfALook);
      const status = await file.stat();
      if (!status.isFile() || status.uid !== this.#limits.userIdentifier || status.nlink !== 1) {
        return undefined;
      }
      if (status.size === sizeAtTheLastLook) {
        return { size: status.size, endOfTheLastInterruption: undefined };
      }
      const length = Math.min(status.size, this.#limits.largestEndInBytes);
      const position = status.size - length;
      const end = Buffer.alloc(length);
      const { bytesRead } = await file.read(end, 0, length, position);
      const text = end.toString("utf8", 0, bytesRead);
      const endOfTheMark = endOfTheMarkOfAnInterruption(text, position > 0);
      return {
        size: status.size,
        endOfTheLastInterruption:
          endOfTheMark === undefined
            ? undefined
            : position + bytesRead - Buffer.byteLength(text.slice(endOfTheMark)),
      };
    } catch {
      return undefined;
    } finally {
      await file?.close().catch(() => undefined);
    }
  }
}
