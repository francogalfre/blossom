import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";

interface Package {
  name: string;
  packageManager?: string;
  dependencies?: Record<string, string>;
}

const root = join(import.meta.dir, "..");
const generated = join(root, "apps", "macos", "generated");
const runtime = join(generated, "runtime", "bun");
const packages = join(generated, "adapters");

function read(path: string): Package {
  return JSON.parse(readFileSync(path, "utf8")) as Package;
}

function fail(reason: string): never {
  console.error(`bundle: ${reason}`);
  process.exit(1);
}

function copyRuntime(): void {
  const pinned = read(join(root, "package.json")).packageManager;
  if (pinned !== `bun@${Bun.version}`) {
    fail(
      `the runtime must be the Bun that package.json pins, ${pinned}, and this is ${Bun.version}`,
    );
  }
  const isTheSame =
    existsSync(runtime) && readFileSync(runtime).equals(readFileSync(process.execPath));
  if (!isTheSame) {
    mkdirSync(dirname(runtime), { recursive: true });
    copyFileSync(process.execPath, runtime);
  }
}

function copyPackages(): void {
  const included = Object.keys(
    read(join(root, "apps", "macos", "package.json")).dependencies ?? {},
  );
  rmSync(packages, { recursive: true, force: true });
  for (const name of included) {
    const identifier = name.split("/").at(-1) ?? "";
    const folder = join(root, "adapters", identifier);
    const description = join(folder, "package.json");
    if (!existsSync(description)) {
      continue;
    }
    if (read(description).name !== name) {
      fail(`adapters/${identifier} is not ${name}; the folder of an adapter is its identifier`);
    }
    const built = join(folder, "build");
    if (!existsSync(join(built, "manifest.json"))) {
      fail(`${name} has no package in ${built}; build it first`);
    }
    cpSync(built, join(packages, identifier), { recursive: true });
  }
}

copyRuntime();
copyPackages();
