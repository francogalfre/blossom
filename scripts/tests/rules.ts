import { describe, expect, test } from "bun:test";

import { findRuleViolations, type SourceFile } from "../rules.ts";

const rulesBrokenBy = (...files: SourceFile[]) =>
  findRuleViolations(files).map((violation) => `${violation.rule}@${violation.line}`);

describe("comments", () => {
  test("are found in every language, alone or after code", () => {
    expect(rulesBrokenBy({ path: "crates/domain/src/a.rs", text: "// why\nfn a() {}" })).toEqual([
      "comments@1",
    ]);
    expect(rulesBrokenBy({ path: "apps/macos/sources/a.swift", text: "let a = 1 // why" })).toEqual(
      ["comments@1"],
    );
    expect(
      rulesBrokenBy({ path: "sdks/adapter/source/a.ts", text: "/* why */\nconst a = 1;" }),
    ).toEqual(["comments@1"]);
    expect(
      rulesBrokenBy({ path: "apps/landing/src/a.tsx", text: "<div>{/* why */}</div>" }),
    ).toEqual(["comments@1"]);
  });

  test("are not confused with strings, addresses or regular expressions", () => {
    expect(
      rulesBrokenBy(
        { path: "a.ts", text: 'const address = "https://example.com"; const b = `// ${address}`;' },
        {
          path: "b.rs",
          text: 'let text = r#"// TODO "quoted""#;\nlet quote = \'"\';\nlet c = "x";',
        },
        { path: "c.swift", text: 'let text = """\n  // inside\n  """\nlet url = "a//b"' },
        { path: "d.tsx", text: '<a href="https://example.com">see https://example.com</a>' },
        { path: "e.ts", text: "const pattern = /\\/\\//;" },
      ),
    ).toEqual([]);
  });
});

describe("markers", () => {
  test("are refused in code but allowed inside text", () => {
    expect(rulesBrokenBy({ path: "a.rs", text: 'fn a() { TODO }\nlet b = "TODO";' })).toEqual([
      "markers@1",
    ]);
  });
});

describe("the app", () => {
  test("prints only in its command-line modes", () => {
    expect(rulesBrokenBy({ path: "apps/macos/sources/a/b.swift", text: "print(value)" })).toEqual([
      "printing@1",
    ]);
    expect(
      rulesBrokenBy({
        path: "apps/macos/sources/application/selftest.swift",
        text: "print(value)",
      }),
    ).toEqual([]);
  });

  test("has no shadows, no relative times and never asks for Accessibility", () => {
    expect(
      rulesBrokenBy({
        path: "apps/macos/sources/presentation/a.swift",
        text: "view.shadow(radius: theme.radius)\nRelativeDateTimeFormatter()\nAXIsProcessTrusted()",
      }),
    ).toEqual(["shadows@1", "relative@2", "accessibility@3"]);
  });

  test("takes visual values from the theme, except in the theme and the logo", () => {
    const view = "content.padding(12).cornerRadius: 4";
    expect(
      rulesBrokenBy({ path: "apps/macos/sources/presentation/tile.swift", text: view }),
    ).toEqual(["literals@1"]);
    expect(
      rulesBrokenBy({ path: "apps/macos/sources/presentation/theme/spacing.swift", text: view }),
    ).toEqual([]);
    expect(
      rulesBrokenBy({
        path: "apps/macos/sources/presentation/tile.swift",
        text: "content.padding(Theme.spacing.small)",
      }),
    ).toEqual([]);
  });

  test("tests wait for a condition instead of sleeping", () => {
    const sleeping = "try await Task.sleep(for: .seconds(1))";
    expect(rulesBrokenBy({ path: "apps/macos/tests/panel.swift", text: sleeping })).toEqual([
      "sleeping@1",
    ]);
    expect(rulesBrokenBy({ path: "apps/macos/tests/eventually.swift", text: sleeping })).toEqual(
      [],
    );
  });
});

describe("abbreviations", () => {
  test("are refused where a name is declared", () => {
    expect(
      rulesBrokenBy(
        { path: "a.ts", text: "const config = read();" },
        { path: "b.rs", text: "let mut msg = String::new();\nfn ctx() {}" },
        { path: "c.rs", text: "let id = 1;" },
      ),
    ).toEqual(["abbreviations@1", "abbreviations@1", "abbreviations@2", "abbreviations@1"]);
  });

  test("allow the id that Identifiable requires and longer names", () => {
    expect(
      rulesBrokenBy(
        { path: "a.swift", text: "var id: SessionIdentifier { identifier }" },
        { path: "b.ts", text: "const configuration = read(); const message = configuration;" },
      ),
    ).toEqual([]);
  });
});

const crate = (root: string): SourceFile[] => [
  { path: "crates/sample/Cargo.toml", text: '[package]\nname = "sample"' },
  { path: "crates/sample/src/lib.rs", text: root },
];

describe("crates", () => {
  test("deny unused code", () => {
    expect(rulesBrokenBy(...crate("pub fn a() {}"))).toEqual(["unused@1"]);
    expect(rulesBrokenBy(...crate("#![deny(unused, dead_code)]\npub fn a() {}"))).toEqual([]);
  });

  test("keep the domain free of dependencies and the core free of Apple frameworks", () => {
    expect(
      rulesBrokenBy(
        { path: "crates/domain/Cargo.toml", text: '[package]\n[dependencies]\nserde = "1"' },
        { path: "crates/domain/src/lib.rs", text: "#![deny(unused, dead_code)]" },
        { path: "crates/bridge/Cargo.toml", text: '[package]\n[dependencies]\nobjc2 = "0.6"' },
        { path: "crates/bridge/src/lib.rs", text: "#![deny(unused, dead_code)]" },
      ),
    ).toEqual(["domain@1", "apple@1"]);
  });
});

test("generated code is never committed", () => {
  expect(rulesBrokenBy({ path: "crates/bridge/generated/blossom.swift", text: "" })).toEqual([
    "generated@1",
  ]);
});

describe("an included adapter", () => {
  const catalog = {
    path: "apps/macos/resources/logos/catalog.json",
    text: '{ "codebuddy": "M0 0" }',
  };

  test("names the logo the catalog has for it", () => {
    expect(
      rulesBrokenBy(catalog, {
        path: "adapters/codebuddy/source/main.ts",
        text: 'const agent = { agentId: "codebuddy", displayName: "CodeBuddy Code" };',
      }),
    ).toEqual(["logo@1"]);
    expect(
      rulesBrokenBy(catalog, {
        path: "adapters/codebuddy/source/main.ts",
        text: 'const agent = { logo: { catalog: "codebuddy" } };',
      }),
    ).toEqual([]);
  });

  test("without a logo in the catalog needs none", () => {
    expect(
      rulesBrokenBy(catalog, { path: "adapters/droid/source/main.ts", text: "const agent = {};" }),
    ).toEqual([]);
  });
});
