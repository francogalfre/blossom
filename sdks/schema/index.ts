import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export interface Definition {
  $ref?: string;
  type?: string | string[];
  format?: string;
  properties?: Record<string, Definition>;
  required?: string[];
  items?: Definition;
  anyOf?: Definition[];
  oneOf?: Definition[];
  enum?: string[];
  const?: string;
  default?: unknown;
  minimum?: number;
  maximum?: number;
  maxLength?: number;
  maxItems?: number;
  additionalProperties?: Definition | boolean;
}

export interface Contract {
  $defs: Record<string, Definition>;
  hostFunctions: Record<string, { output: Definition }>;
}

export type Shape =
  | { kind: "text"; isNullable: boolean; fallback: string }
  | { kind: "number"; type: string; isNullable: boolean; fallback: number }
  | { kind: "boolean" }
  | { kind: "list"; item: Shape }
  | { kind: "map" }
  | { kind: "record"; name: string; isNullable: boolean }
  | { kind: "choice"; name: string; isNullable: boolean };

export interface Field {
  name: string;
  shape: Shape;
  isRequired: boolean;
  isSkippedWhenEmpty: boolean;
  maximumLength: number | undefined;
  maximumCount: number | undefined;
}

export interface Schema {
  contract: Contract;
  className: (name: string) => string;
  shapeOf: (definition: Definition) => Shape;
  fieldsOf: (definition: Definition, skipped: string[]) => Field[];
}

const contractFile = join(
  resolve(import.meta.dir, "..", ".."),
  "crates",
  "protocol",
  "generated",
  "plugin.json",
);

export function capitalized(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export function camelCased(text: string): string {
  return text.replaceAll(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

export function discriminatorOf(variants: Definition[]): string | undefined {
  const first = variants[0]?.properties ?? {};
  return Object.keys(first).find((property) =>
    variants.every((variant) => variant.properties?.[property]?.const !== undefined),
  );
}

export function readSchema(integerTypes: Record<string, string>): Schema {
  const contract = JSON.parse(readFileSync(contractFile, "utf8")) as Contract;
  const classNames = new Map<string, string>(
    Object.keys(contract.$defs).map((name) => [name, name]),
  );
  for (const [hostFunction, { output }] of Object.entries(contract.hostFunctions)) {
    classNames.set(referenced(output), `${capitalized(hostFunction)}Reply`);
  }

  function definitionOf(name: string): Definition {
    const definition = contract.$defs[name];
    if (definition === undefined) {
      throw new Error(`the contract has no definition ${name}`);
    }
    return definition;
  }

  function className(name: string): string {
    return classNames.get(name) ?? name;
  }

  function shapeOf(definition: Definition): Shape {
    const nullableReference = definition.anyOf?.find((member) => member.$ref !== undefined);
    if (definition.$ref !== undefined || nullableReference !== undefined) {
      const name = referenced(nullableReference ?? definition);
      const isNullable = nullableReference !== undefined;
      return definitionOf(name).enum === undefined
        ? { kind: "record", name: className(name), isNullable }
        : { kind: "choice", name, isNullable };
    }
    const declared = types(definition);
    const isNullable = declared.includes("null");
    if (isNullable && !declared.includes("string") && !declared.includes("integer")) {
      throw new Error(`no nullable shape for ${JSON.stringify(definition)}`);
    }
    if (declared.includes("string")) {
      const fallback = typeof definition.default === "string" ? definition.default : "";
      return { kind: "text", isNullable, fallback };
    }
    if (declared.includes("integer")) {
      const type = integerTypes[definition.format ?? ""];
      if (type === undefined) {
        throw new Error(`no type for the integer format ${definition.format}`);
      }
      const isConstant =
        definition.minimum !== undefined && definition.minimum === definition.maximum;
      return {
        kind: "number",
        type,
        isNullable,
        fallback: isConstant ? (definition.minimum ?? 0) : 0,
      };
    }
    if (declared.includes("boolean")) {
      return { kind: "boolean" };
    }
    if (declared.includes("array") && definition.items !== undefined) {
      return { kind: "list", item: shapeOf(definition.items) };
    }
    if (declared.includes("object") && typeof definition.additionalProperties === "object") {
      return { kind: "map" };
    }
    throw new Error(`no shape for ${JSON.stringify(definition)}`);
  }

  function fieldsOf(definition: Definition, skipped: string[]): Field[] {
    const required = new Set(definition.required ?? []);
    return Object.entries(definition.properties ?? {})
      .filter(([name]) => !skipped.includes(name))
      .map(([name, property]) => ({
        name,
        shape: shapeOf(property),
        isRequired: required.has(name),
        isSkippedWhenEmpty: !required.has(name) && property.default === undefined,
        maximumLength: property.maxLength,
        maximumCount: property.maxItems,
      }));
  }

  return { contract, className, shapeOf, fieldsOf };
}

function referenced(definition: Definition): string {
  const reference = definition.$ref;
  if (reference === undefined) {
    throw new Error(`expected a reference, found ${JSON.stringify(definition)}`);
  }
  return reference.replace("#/$defs/", "");
}

function types(definition: Definition): string[] {
  const type = definition.type;
  return type === undefined ? [] : Array.isArray(type) ? type : [type];
}
