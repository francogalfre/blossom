import { adapters } from "./adapters";

type Manifest = {
  blossom?: { adapter?: unknown };
};

const readme = Object.values(
  import.meta.glob<string>("../../../../../README.md", { eager: true, import: "default" }),
).join("");

const manifests = import.meta.glob<Manifest>("../../../../../adapters/*/package.json", {
  eager: true,
  import: "default",
});

const row = /^\| \[[^\]]+\]\(adapters\/(?<identifier>[a-z]+)\/README\.md\) \|/gm;

function rowsOfTheReadme(): string[] {
  return [...readme.matchAll(row)].map((match) => match.groups?.identifier ?? "");
}

function includedAdapters(): string[] {
  return Object.entries(manifests)
    .filter(([, manifest]) => manifest.blossom?.adapter !== undefined)
    .map(([path]) => path.split("/").at(-2) ?? path);
}

function missing(identifiers: readonly string[], others: readonly string[]): string[] {
  return identifiers.filter((identifier) => !others.includes(identifier));
}

export function checkIncludedAdapters() {
  const written = rowsOfTheReadme();
  const included = includedAdapters();
  const listed = adapters.map((adapter) => adapter.identifier);
  const disagreements = [
    {
      reason: "adapters missing from the table of the README",
      identifiers: missing(included, written),
    },
    { reason: "rows of the README without an adapter", identifiers: missing(written, included) },
    {
      reason: "rows of the README missing from the landing",
      identifiers: missing(written, listed),
    },
    {
      reason: "agents of the landing without a row in the README",
      identifiers: missing(listed, written),
    },
  ].filter((disagreement) => disagreement.identifiers.length > 0);

  if (disagreements.length === 0) {
    return;
  }

  throw new Error(
    disagreements
      .map((disagreement) => `${disagreement.reason}: ${disagreement.identifiers.join(", ")}`)
      .join("; "),
  );
}
