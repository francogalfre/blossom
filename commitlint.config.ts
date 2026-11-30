import type { Plugin, UserConfig } from "@commitlint/types";

const error = 2;

const types = [
  "feat",
  "fix",
  "refactor",
  "perf",
  "style",
  "docs",
  "test",
  "build",
  "ci",
  "chore",
  "revert",
];

/** Scopes mirror the single-word folders of the repository. */
const scopes = [
  "macos",
  "domain",
  "application",
  "infrastructure",
  "protocol",
  "bridge",
  "adapter",
  "plugin",
  "mock",
  "theme",
  "docs",
  "repo",
  "ci",
];

const nonAsciiLetter = /(?![a-zA-Z])\p{Letter}/u;

/** Cheap guard for english-only headers: accents and ñ never appear in english. */
const english: Plugin = {
  rules: {
    "header-ascii": ({ header }) => [
      !nonAsciiLetter.test(header ?? ""),
      "header must be written in english (ascii letters only)",
    ],
  },
};

const configuration: UserConfig = {
  extends: ["@commitlint/config-conventional"],
  plugins: [english],
  parserPreset: {
    parserOpts: {
      // Trailers start the footer, so the lowercase body rule never sees them.
      noteKeywords: ["BREAKING CHANGE", "Co-Authored-By", "Signed-off-by"],
    },
  },
  rules: {
    "type-enum": [error, "always", types],
    "scope-enum": [error, "always", scopes],
    "header-max-length": [error, "always", 72],
    "header-case": [error, "always", "lower-case"],
    "header-ascii": [error, "always"],
    "body-case": [error, "always", "lower-case"],
  },
};

export default configuration;
