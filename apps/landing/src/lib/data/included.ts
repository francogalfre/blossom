import { adapters } from "./adapters";

export type Facts = {
  shows: string;
  answers: string;
  state: string;
  guide: string;
};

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

const row =
  /^\| \[[^\]]+\]\(adapters\/(?<identifier>[a-z]+)\/README\.md\) \| (?<shows>[^|]+) \| (?<answers>[^|]+) \| (?<state>[^|]+) \|$/gm;

function rowsOfTheReadme(): Record<string, Facts> {
  return Object.fromEntries(
    [...readme.matchAll(row)].map((match) => {
      const { identifier = "", shows = "", answers = "", state = "" } = match.groups ?? {};
      const guide = `adapters/${identifier}/README.md`;

      return [identifier, { shows, answers, state, guide }];
    }),
  );
}

function includedAdapters(): string[] {
  return Object.entries(manifests)
    .filter(([, manifest]) => manifest.blossom?.adapter !== undefined)
    .map(([path]) => path.split("/").at(-2) ?? path);
}

function checked(rows: Record<string, Facts>): Record<string, Facts> {
  const listed = adapters.map((adapter) => adapter.identifier);
  const written = Object.keys(rows);
  const included = includedAdapters();
  const disagreements = [
    {
      reason: "adapters missing from the table of the README",
      identifiers: included.filter((identifier) => !written.includes(identifier)),
    },
    {
      reason: "rows of the README without an adapter",
      identifiers: written.filter((identifier) => !included.includes(identifier)),
    },
    {
      reason: "rows of the README without a tile in the landing",
      identifiers: written.filter((identifier) => !listed.includes(identifier)),
    },
    {
      reason: "tiles of the landing without a row in the README",
      identifiers: listed.filter((identifier) => !written.includes(identifier)),
    },
  ].filter((disagreement) => disagreement.identifiers.length > 0);

  if (disagreements.length > 0) {
    throw new Error(
      disagreements
        .map((disagreement) => `${disagreement.reason}: ${disagreement.identifiers.join(", ")}`)
        .join("; "),
    );
  }

  return rows;
}

export const facts: Readonly<Record<string, Facts>> = checked(rowsOfTheReadme());
