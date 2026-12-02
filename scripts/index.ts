import { resolve } from "node:path";

const repositoryRoot = resolve(import.meta.dir, "..");
const checkFlag = "--check";
const given = process.argv.slice(2);

if (given.some((argument) => argument !== checkFlag)) {
  console.error("usage: bun run index [-- --check]");
  process.exit(2);
}

const isCheck = given.includes(checkFlag);
const flag = isCheck ? [checkFlag] : [];
const steps = [
  ["cargo", "run", "--quiet", "--package", "blossom-harness", "--bin", "index", "--", ...flag],
  ["bun", "scripts/table.ts", ...flag],
  ["oxfmt", ...flag, "plugins/index.json"],
];

for (const step of steps) {
  const { exitCode } = Bun.spawnSync(step, {
    cwd: repositoryRoot,
    stdio: ["inherit", "inherit", "inherit"],
  });
  if (exitCode !== 0) {
    process.exit(exitCode);
  }
}
