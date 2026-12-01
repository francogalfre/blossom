#!/usr/bin/env bun
import asc from "assemblyscript/asc";
import binaryen from "binaryen";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";

interface PluginPackage {
  blossom?: { module?: string };
}

interface Imported {
  name: string;
  module: string;
  base: string;
  params: binaryen.Type;
  results: binaryen.Type;
}

const sdkFolder = resolve(import.meta.dir, "..");
const pluginFolder = process.cwd();
const entry = join("assembly", "index.ts");
const compiledName = "plugin.wasm";
const startedGlobal = "blossom~started";
const notStartedState = 0;
const startingState = 1;
const startedState = 2;
const hostModules: Record<string, string> = {
  kernel: "extism:host/env",
  user: "extism:host/user",
};
const features =
  binaryen.Features.MVP |
  binaryen.Features.MutableGlobals |
  binaryen.Features.SignExt |
  binaryen.Features.NontrappingFPToInt |
  binaryen.Features.BulkMemory |
  binaryen.Features.BulkMemoryOpt;

function declaredIn(file: string): Set<string> {
  const source = readFileSync(join(sdkFolder, "assembly", "host", file), "utf8");
  return new Set(
    [...source.matchAll(/export declare function (\w+)/g)].map((match) => match[1] ?? ""),
  );
}

function destination(): string {
  const manifest = JSON.parse(
    readFileSync(join(pluginFolder, "package.json"), "utf8"),
  ) as PluginPackage;
  const module = manifest.blossom?.module;
  if (module === undefined) {
    throw new Error("package.json names no blossom.module to write");
  }
  const written = resolve(pluginFolder, module);
  if (!written.startsWith(pluginFolder + sep)) {
    throw new Error("blossom.module of package.json must name a file inside the plugin");
  }
  return written;
}

async function compiled(): Promise<Uint8Array> {
  let binary: Uint8Array | undefined;
  const { error, stderr } = await asc.main(
    [
      entry,
      "--outFile",
      compiledName,
      "--runtime",
      "incremental",
      "--optimize",
      "--use",
      "abort=~lib/@blossom/assemblyscript/assembly/abort/aborted",
    ],
    {
      writeFile(name: string, contents: Uint8Array | string) {
        if (name === compiledName && typeof contents !== "string") {
          binary = contents;
        }
      },
    },
  );
  if (error !== null || binary === undefined) {
    throw new Error(`${stderr.toString()}${error?.message ?? "the compiler wrote no module"}`);
  }
  return binary;
}

function importsOf(module: binaryen.Module): Imported[] {
  const imports: Imported[] = [];
  for (let index = 0; index < module.getNumFunctions(); index++) {
    const imported = binaryen.getFunctionInfo(module.getFunctionByIndex(index));
    if (imported.module !== null && imported.module !== "" && imported.base !== null) {
      imports.push({ ...imported, module: imported.module, base: imported.base });
    }
  }
  return imports;
}

function refusedImports(module: binaryen.Module): string[] {
  const offered: Record<string, Set<string>> = {
    kernel: declaredIn("kernel.ts"),
    user: declaredIn("user.ts"),
  };
  return importsOf(module)
    .filter((imported) => !offered[imported.module]?.has(imported.base))
    .map((imported) => `${imported.module}.${imported.base}`);
}

function renameImports(module: binaryen.Module): void {
  for (const imported of importsOf(module)) {
    module.removeFunction(imported.name);
    module.addFunctionImport(
      imported.name,
      hostModules[imported.module] ?? imported.module,
      imported.base,
      imported.params,
      imported.results,
    );
  }
}

function startOnFirstCall(module: binaryen.Module): void {
  const start = module.getStart();
  if (start === 0) {
    return;
  }
  const started = binaryen.getFunctionInfo(start).name;
  module.setStart(0 as unknown as binaryen.FunctionRef);
  module.addGlobal(startedGlobal, binaryen.i32, true, module.i32.const(notStartedState));
  const exported = [];
  for (let index = 0; index < module.getNumExports(); index++) {
    const exportDescription = binaryen.getExportInfo(module.getExportByIndex(index));
    if (exportDescription.kind === binaryen.ExternalFunction) {
      exported.push(binaryen.getFunctionInfo(module.getFunction(exportDescription.value)));
    }
  }
  for (const exportedFunction of exported) {
    const starting = module.if(
      module.i32.ne(module.global.get(startedGlobal, binaryen.i32), module.i32.const(startedState)),
      module.block(null, [
        module.if(
          module.i32.eq(
            module.global.get(startedGlobal, binaryen.i32),
            module.i32.const(startingState),
          ),
          module.unreachable(),
        ),
        module.global.set(startedGlobal, module.i32.const(startingState)),
        module.call(started, [], binaryen.none),
        module.global.set(startedGlobal, module.i32.const(startedState)),
      ]),
    );
    module.removeFunction(exportedFunction.name);
    module.addFunction(
      exportedFunction.name,
      exportedFunction.params,
      exportedFunction.results,
      exportedFunction.vars,
      module.block(null, [starting, exportedFunction.body], exportedFunction.results),
    );
  }
}

const binary = await compiled();
const module = binaryen.readBinary(binary);
module.setFeatures(features);
const refused = refusedImports(module);
if (refused.length > 0) {
  throw new Error(
    `the plugin imports ${refused.join(", ")}, which the host does not offer: Math.random, Date, trace and console have no place in a plugin`,
  );
}
renameImports(module);
startOnFirstCall(module);
if (!module.validate()) {
  throw new Error("the module is not valid once its start moved into its exports");
}
module.optimize();
const written = destination();
mkdirSync(dirname(written), { recursive: true });
writeFileSync(written, module.emitBinary());
module.dispose();
