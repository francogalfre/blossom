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
  "claude",
  "actions",
  "codex",
  "gemini",
  "cursor",
  "opencode",
  "copilot",
  "landing",
  "theme",
  "documentation",
  "repo",
  "ci",
];

const nonAsciiLetter = /(?![a-zA-Z])\p{Letter}/u;
const coAuthorTrailer = /^co-authored-by:/im;

const english: Plugin = {
  rules: {
    "header-ascii": ({ header }) => [
      !nonAsciiLetter.test(header ?? ""),
      "header must be written in english (ascii letters only)",
    ],
    "trailer-authorship": ({ raw }) => [
      !coAuthorTrailer.test(raw ?? ""),
      "commits must not credit a co-author",
    ],
  },
};

const configuration: UserConfig = {
  extends: ["@commitlint/config-conventional"],
  plugins: [english],
  parserPreset: {
    parserOpts: {
      noteKeywords: ["BREAKING CHANGE", "Signed-off-by"],
    },
  },
  rules: {
    "type-enum": [error, "always", types],
    "scope-enum": [error, "always", scopes],
    "header-max-length": [error, "always", 72],
    "header-case": [error, "always", "lower-case"],
    "header-ascii": [error, "always"],
    "trailer-authorship": [error, "always"],
    "body-case": [error, "always", "lower-case"],
  },
};

export default configuration;
