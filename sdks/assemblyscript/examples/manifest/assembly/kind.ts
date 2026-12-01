import { JsonKind, JsonValue, parse } from "@blossom/assemblyscript";

import { Project } from "./project";
import { hasTable, value } from "./toml";

export class Kind {
  path: string;
  read: (text: string) => Project | null;

  constructor(path: string, read: (text: string) => Project | null) {
    this.path = path;
    this.read = read;
  }
}

export const KINDS: Kind[] = [
  new Kind("~/.config/blossom/manifest/package.json", node),
  new Kind("~/.config/blossom/manifest/Cargo.toml", rust),
  new Kind("~/.config/blossom/manifest/pyproject.toml", python),
];

class Field {
  isReadable: boolean;
  text: string | null;

  constructor(isReadable: boolean, text: string | null) {
    this.isReadable = isReadable;
    this.text = text;
  }
}

function node(text: string): Project | null {
  const parsed = parse(text);
  if (parsed === null || parsed.kind != JsonKind.Fields) {
    return null;
  }
  const name = optionalText(parsed, "name");
  const version = optionalText(parsed, "version");
  if (!name.isReadable || !version.isReadable) {
    return null;
  }
  return new Project("Node", name.text, version.text);
}

function rust(text: string): Project | null {
  let name = value(text, "package", "name");
  if (name === null && hasTable(text, "workspace")) {
    name = "workspace";
  }
  let version = value(text, "package", "version");
  if (version === null) {
    version = value(text, "workspace.package", "version");
  }
  return new Project("Rust", name, version);
}

function python(text: string): Project | null {
  let name = value(text, "project", "name");
  if (name === null) {
    name = value(text, "tool.poetry", "name");
  }
  let version = value(text, "project", "version");
  if (version === null) {
    version = value(text, "tool.poetry", "version");
  }
  return new Project("Python", name, version);
}

function optionalText(fields: JsonValue, name: string): Field {
  const found = fields.field(name);
  if (found === null || found.kind == JsonKind.Null) {
    return new Field(true, null);
  }
  const text = found.string();
  return new Field(text !== null, text);
}
