import { closeSync, constants, fstatSync, lstatSync, openSync, readSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";

export interface Repository {
  name: string;
  branch: string;
}

interface GitFolders {
  repositoryFolder: string;
  gitFolder: string;
}

const largestPointer = 4096;
const deepestFolder = 64;
const longestName = 255;
const shortHashLength = 7;
const prefixOfAPointer = "gitdir: ";
const prefixOfABranch = "ref: refs/heads/";
const hashOfACommit = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/u;
const charactersThatActOrHide = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Cn}]/u;
const folderOfLinkedWorktrees = "worktrees";
const nameOfTheGitFolder = ".git";
const suffixOfABareRepository = ".git";

export function readRepository(folder: string): Repository | undefined {
  try {
    if (!isAbsolute(folder)) {
      return undefined;
    }
    const folders = gitFoldersAbove(resolve(folder));
    if (folders === undefined) {
      return undefined;
    }
    const name = repositoryNameOf(folders);
    const branch = branchOf(folders.gitFolder);
    return name === undefined || branch === undefined ? undefined : { name, branch };
  } catch {
    return undefined;
  }
}

function gitFoldersAbove(folder: string): GitFolders | undefined {
  const home = homedir();
  let current = folder;
  for (let depth = 0; depth < deepestFolder; depth += 1) {
    if (current === home || current === dirname(current)) {
      return undefined;
    }
    const entry = join(current, nameOfTheGitFolder);
    const status = statusOrNothing(entry);
    if (status?.isDirectory()) {
      return { repositoryFolder: current, gitFolder: entry };
    }
    if (status?.isFile()) {
      return pointedFolders(current, entry);
    }
    if (status !== undefined) {
      return undefined;
    }
    current = dirname(current);
  }
  return undefined;
}

function pointedFolders(repositoryFolder: string, pointerFile: string): GitFolders | undefined {
  const pointer = smallFileOrNothing(pointerFile);
  if (pointer === undefined || !pointer.startsWith(prefixOfAPointer)) {
    return undefined;
  }
  const target = pointer.slice(prefixOfAPointer.length).trim();
  return target === ""
    ? undefined
    : { repositoryFolder, gitFolder: resolve(repositoryFolder, target) };
}

function repositoryNameOf({ repositoryFolder, gitFolder }: GitFolders): string | undefined {
  const commonPointer = smallFileOrNothing(join(gitFolder, "commondir"));
  if (commonPointer === undefined) {
    return plainNameOrNothing(basename(repositoryFolder));
  }
  const commonFolder = resolve(gitFolder, commonPointer.trim());
  const isALinkedWorktree =
    basename(dirname(gitFolder)) === folderOfLinkedWorktrees &&
    dirname(dirname(gitFolder)) === commonFolder;
  if (!isALinkedWorktree) {
    return undefined;
  }
  const commonName = basename(commonFolder);
  if (commonName === nameOfTheGitFolder) {
    return plainNameOrNothing(basename(dirname(commonFolder)));
  }
  return plainNameOrNothing(
    commonName.endsWith(suffixOfABareRepository)
      ? commonName.slice(0, -suffixOfABareRepository.length)
      : commonName,
  );
}

function branchOf(gitFolder: string): string | undefined {
  const head = smallFileOrNothing(join(gitFolder, "HEAD"))?.trim();
  if (head === undefined) {
    return undefined;
  }
  if (head.startsWith(prefixOfABranch)) {
    return plainNameOrNothing(head.slice(prefixOfABranch.length));
  }
  return hashOfACommit.test(head) ? head.slice(0, shortHashLength) : undefined;
}

function plainNameOrNothing(name: string): string | undefined {
  return name !== "" &&
    name.length <= longestName &&
    name.trim() === name &&
    !charactersThatActOrHide.test(name)
    ? name
    : undefined;
}

function statusOrNothing(path: string): ReturnType<typeof lstatSync> | undefined {
  try {
    return lstatSync(path);
  } catch {
    return undefined;
  }
}

function smallFileOrNothing(path: string): string | undefined {
  let descriptor: number;
  try {
    descriptor = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  } catch {
    return undefined;
  }
  try {
    const status = fstatSync(descriptor);
    if (!status.isFile() || status.size > largestPointer) {
      return undefined;
    }
    const buffer = Buffer.alloc(largestPointer + 1);
    const length = readSync(descriptor, buffer, 0, buffer.length, 0);
    return length > largestPointer ? undefined : buffer.toString("utf8", 0, length);
  } finally {
    closeSync(descriptor);
  }
}
