import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import {
  feedOf,
  hasLink,
  isDate,
  isUpdateKey,
  readProject,
  sectionOf,
  trustsTheMarker,
  versionOf,
} from "../release.ts";

const repositoryRoot = join(import.meta.dir, "..", "..");

const changelog = `# Changelog

## [Unreleased]

- Something to come.

## [1.2.0] - 2026-11-30

### Added

- Peek groups the sessions of each agent.

## [1.1.0] - 2026-10-01

- An older line.

[Unreleased]: https://github.com/galfrevn/blossom/compare/v1.2.0...HEAD
[1.2.0]: https://github.com/galfrevn/blossom/releases/tag/v1.2.0
`;

describe("the tag of a release", () => {
  test("is a version with three numbers and nothing else", () => {
    expect(versionOf("v1.2.3")).toBe("1.2.3");
    expect(versionOf("v0.10.0")).toBe("0.10.0");
    for (const refused of ["1.2.3", "v1.2", "v01.2.3", "v1.2.3-beta.1", "v1.2.3.4", "v1.2.3 "]) {
      expect(versionOf(refused)).toBeUndefined();
    }
  });
});

describe("the project", () => {
  test("gives the version, the build, the system, Sparkle, the feed and the key", () => {
    const project = readProject(
      readFileSync(join(repositoryRoot, "apps/macos/project.yml"), "utf8"),
    );

    expect(project.version).toMatch(/^\d+\.\d+\.\d+$/);
    expect(project.build).toBeGreaterThan(0);
    expect(project.minimumSystem).toBe("14.0");
    expect(project.sparkle).toMatch(/^\d+\.\d+\.\d+$/);
    expect(project.feed).toEndWith("/releases/latest/download/appcast.xml");
    expect(project.publicKey.length).toBeGreaterThan(0);
  });
});

describe("the changelog", () => {
  test("gives the text of a section up to the next one", () => {
    expect(sectionOf(changelog, "1.2.0")).toEqual({
      date: "2026-11-30",
      notes: "### Added\n\n- Peek groups the sessions of each agent.",
    });
    expect(sectionOf(changelog, "1.1.0")?.notes).toBe("- An older line.");
    expect(sectionOf(changelog, "Unreleased")).toEqual({
      date: undefined,
      notes: "- Something to come.",
    });
    expect(sectionOf(changelog, "1.3.0")).toBeUndefined();
  });

  test("needs a link for the version", () => {
    expect(hasLink(changelog, "1.2.0")).toBe(true);
    expect(hasLink(changelog, "1.1.0")).toBe(false);
  });

  test("dates a section with a real day that is not in the future", () => {
    expect(isDate("2026-11-30", "2026-12-02")).toBe(true);
    expect(isDate("2026-12-02", "2026-12-02")).toBe(true);
    expect(isDate("2026-12-03", "2026-12-02")).toBe(false);
    expect(isDate("2026-02-30", "2026-12-02")).toBe(false);
    expect(isDate("30-11-2026", "2026-12-02")).toBe(false);
  });
});

describe("the keys", () => {
  test("of the catalog cannot be the marker alone", () => {
    expect(trustsTheMarker("pub const KEYS: [&str; 1] = [MARKER];")).toBe(true);
    expect(trustsTheMarker('pub const KEYS: [&str; 2] = [MARKER, "ab12"];')).toBe(true);
    expect(trustsTheMarker('pub const KEYS: [&str; 1] = ["ab12"];')).toBe(false);
    expect(trustsTheMarker("pub const KEYS: [&str; 1] = [MAINTAINER];")).toBe(false);
  });

  test("of Sparkle is 32 bytes in base64", () => {
    expect(isUpdateKey(Buffer.alloc(32, 7).toString("base64"))).toBe(true);
    expect(isUpdateKey("the-public-key-of-the-maintainer-goes-here")).toBe(false);
    expect(isUpdateKey(Buffer.alloc(31, 7).toString("base64"))).toBe(false);
  });
});

describe("the feed", () => {
  test("has one item that points to the archive and leaves the signature empty", () => {
    const feed = feedOf({
      version: "1.2.0",
      build: 7,
      minimumSystem: "14.0",
      notes: "- Fixes <a> & <b>.",
      address: "https://github.com/galfrevn/blossom/releases/download/v1.2.0/Blossom-1.2.0.zip",
      length: 1234,
    });

    expect(feed.match(/<item>/g)).toHaveLength(1);
    expect(feed).toContain("<sparkle:version>7</sparkle:version>");
    expect(feed).toContain("<sparkle:shortVersionString>1.2.0</sparkle:shortVersionString>");
    expect(feed).toContain("- Fixes &lt;a&gt; &amp; &lt;b&gt;.");
    expect(feed).toContain(
      '<enclosure url="https://github.com/galfrevn/blossom/releases/download/v1.2.0/Blossom-1.2.0.zip" length="1234" type="application/octet-stream" sparkle:edSignature=""/>',
    );
  });
});
