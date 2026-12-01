import { parse } from "@blossom/javascript";

import { hasTable, value } from "./toml";

export interface Project {
  label: string;
  name: string | null;
  version: string | null;
}

export interface Kind {
  path: string;
  read: (text: string) => Project | null;
}

const NODE_FIELDS = ["name", "version"];

export const KINDS: Kind[] = [
  { path: "~/.config/blossom/manifest/package.json", read: node },
  { path: "~/.config/blossom/manifest/Cargo.toml", read: rust },
  { path: "~/.config/blossom/manifest/pyproject.toml", read: python },
];

function node(text: string): Project | null {
  const read = parse(text);
  const fields: unknown[] | undefined = Array.isArray(read)
    ? read.length === NODE_FIELDS.length
      ? read
      : undefined
    : typeof read === "object" &&
        read !== null &&
        Object.keys(read).every((key) => key.isWellFormed())
      ? NODE_FIELDS.map((name) =>
          Object.hasOwn(read, name) ? (read as Record<string, unknown>)[name] : null,
        )
      : undefined;
  if (fields === undefined || !fields.every(isText)) {
    return null;
  }
  const [name, version] = fields as Array<string | null>;
  return { label: "Node", name: name ?? null, version: version ?? null };
}

function isText(field: unknown): boolean {
  return field === null || (typeof field === "string" && field.isWellFormed());
}

function rust(text: string): Project {
  return {
    label: "Rust",
    name: value(text, "package", "name") ?? (hasTable(text, "workspace") ? "workspace" : null),
    version: value(text, "package", "version") ?? value(text, "workspace.package", "version"),
  };
}

function python(text: string): Project {
  return {
    label: "Python",
    name: value(text, "project", "name") ?? value(text, "tool.poetry", "name"),
    version: value(text, "project", "version") ?? value(text, "tool.poetry", "version"),
  };
}
