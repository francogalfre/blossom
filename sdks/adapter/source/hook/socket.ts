import { chmodSync, lstatSync, mkdirSync, rmSync } from "node:fs";
import { createConnection } from "node:net";
import { userInfo } from "node:os";
import { dirname } from "node:path";

const longestSocketPathInBytes = 103;
const modeOfAFolderOfTheUserOnly = 0o700;
const modeOfASocketOfTheUserOnly = 0o600;
const maskThatCreatesForTheUserOnly = 0o177;
const refusalOfASocketNobodyListensOn = "ECONNREFUSED";

export async function claimSocketPath(socketPath: string): Promise<void> {
  refuseALongPath(socketPath);
  keepForTheUserOnly(dirname(socketPath));
  await removeIfNobodyListens(socketPath);
}

export function createdForTheUserOnly<Server>(socketPath: string, listen: () => Server): Server {
  const earlierMask = process.umask(maskThatCreatesForTheUserOnly);
  try {
    const server = listen();
    chmodSync(socketPath, modeOfASocketOfTheUserOnly);
    return server;
  } finally {
    process.umask(earlierMask);
  }
}

export function ownershipOf(socketPath: string): () => boolean {
  const ownSocket = lstatSync(socketPath);
  return () => {
    const socket = lstatSync(socketPath, { throwIfNoEntry: false });
    return socket?.ino === ownSocket.ino && socket.dev === ownSocket.dev;
  };
}

function refuseALongPath(socketPath: string): void {
  const bytes = Buffer.byteLength(socketPath);
  if (bytes > longestSocketPathInBytes) {
    throw new Error(
      `the path of the socket is ${bytes} bytes long and a socket takes ${longestSocketPathInBytes} at most: ${socketPath}`,
    );
  }
}

function keepForTheUserOnly(folder: string): void {
  mkdirSync(folder, { recursive: true, mode: modeOfAFolderOfTheUserOnly });
  const status = lstatSync(folder);
  if (!status.isDirectory()) {
    throw new Error(`${folder} is not a folder of its own`);
  }
  if (status.uid !== userInfo().uid) {
    throw new Error(`${folder} belongs to another user`);
  }
  if ((status.mode & 0o777) !== modeOfAFolderOfTheUserOnly) {
    chmodSync(folder, modeOfAFolderOfTheUserOnly);
  }
}

async function removeIfNobodyListens(socketPath: string): Promise<void> {
  const status = lstatSync(socketPath, { throwIfNoEntry: false });
  if (status === undefined) {
    return;
  }
  if (status.isSymbolicLink()) {
    rmSync(socketPath);
    return;
  }
  const failure = await failureToConnectTo(socketPath);
  if (failure === undefined) {
    throw new Error(`another adapter is listening on ${socketPath}`);
  }
  if (failure !== refusalOfASocketNobodyListensOn) {
    throw new Error(`${socketPath} is not a socket an adapter left behind: ${failure}`);
  }
  rmSync(socketPath);
}

function failureToConnectTo(socketPath: string): Promise<string | undefined> {
  return new Promise((resolve) => {
    const connection = createConnection(socketPath);
    connection.once("connect", () => {
      connection.destroy();
      resolve(undefined);
    });
    connection.once("error", (error: NodeJS.ErrnoException) => {
      resolve(error.code ?? error.message);
    });
  });
}
