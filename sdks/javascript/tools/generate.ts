import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import {
  type Definition,
  type Field,
  type Shape,
  camelCased,
  capitalized,
  discriminatorOf,
  readSchema,
} from "@blossom/schema";

const generatedFolder = join(resolve(import.meta.dir, ".."), "generated");
const integerTypes: Record<string, string> = {
  uint16: "number",
  uint32: "number",
  uint64: "number",
  int32: "number",
};

const { contract, className, fieldsOf } = readSchema(integerTypes);

function typeOf(shape: Shape): string {
  switch (shape.kind) {
    case "text":
      return shape.isNullable ? "string | null" : "string";
    case "number":
      return shape.isNullable ? `${shape.type} | null` : shape.type;
    case "boolean":
      return "boolean";
    case "list":
      return `Array<${typeOf(shape.item)}>`;
    case "map":
      return "Record<string, string>";
    case "record":
    case "choice":
      return shape.isNullable ? `${shape.name} | null` : shape.name;
  }
}

function members(fields: Field[], indentation: string): string[] {
  return fields.map(
    (field) => `${indentation}${field.name}${field.isRequired ? "" : "?"}: ${typeOf(field.shape)};`,
  );
}

function limits(name: string, fields: Field[]): string[] {
  const bounded = fields.flatMap((field) => [
    ...(field.maximumLength === undefined
      ? []
      : [`  maximum${capitalized(field.name)}Length: ${field.maximumLength},`]),
    ...(field.maximumCount === undefined
      ? []
      : [`  maximum${capitalized(field.name)}Count: ${field.maximumCount},`]),
  ]);
  return bounded.length === 0
    ? []
    : ["", `export const ${name}Limits = {`, ...bounded, "} as const;"];
}

function record(name: string, definition: Definition): string[] {
  const fields = fieldsOf(definition, []);
  return [
    `export interface ${className(name)} {`,
    ...members(fields, "  "),
    "}",
    ...limits(className(name), fields),
  ];
}

function tagged(name: string, variants: Definition[], discriminator: string): string[] {
  return [
    `export type ${name} =`,
    ...variants.map((variant, index) => {
      const tag = variant.properties?.[discriminator]?.const ?? "";
      const fields = members(fieldsOf(variant, [discriminator]), " ");
      const ending = index === variants.length - 1 ? ";" : "";
      return `  | { ${discriminator}: ${JSON.stringify(tag)};${fields.join("")} }${ending}`;
    }),
  ];
}

function keyed(name: string, variants: Definition[]): string[] {
  return [
    `export type ${className(name)} =`,
    ...variants.map((variant, index) => {
      const fields = members(fieldsOf(variant, []), " ");
      const ending = index === variants.length - 1 ? ";" : "";
      return `  | {${fields.join("")} }${ending}`;
    }),
  ];
}

function choice(name: string, values: string[]): string[] {
  return [
    `export const ${name} = {`,
    ...values.map((value) => `  ${camelCased(value)}: ${JSON.stringify(value)},`),
    "} as const;",
    "",
    `export type ${name} = (typeof ${name})[keyof typeof ${name}];`,
  ];
}

function generated(name: string, definition: Definition): string[] {
  if (definition.enum !== undefined) {
    return choice(name, definition.enum);
  }
  if (definition.properties !== undefined) {
    return record(name, definition);
  }
  const variants = definition.oneOf;
  if (variants !== undefined) {
    const discriminator = discriminatorOf(variants);
    return discriminator === undefined
      ? keyed(name, variants)
      : tagged(name, variants, discriminator);
  }
  throw new Error(`no form for ${name}`);
}

const contractVersion = contract.$defs["PluginManifest"]?.properties?.["contractVersion"]?.minimum;
if (contractVersion === undefined) {
  throw new Error("the manifest has no version of the contract");
}

const source = [
  `export const CONTRACT_VERSION = ${contractVersion};`,
  "",
  ...Object.entries(contract.$defs)
    .toSorted(([first], [second]) => first.localeCompare(second))
    .flatMap(([name, definition]) => [...generated(name, definition), ""]),
].join("\n");

mkdirSync(generatedFolder, { recursive: true });
writeFileSync(join(generatedFolder, "contract.ts"), source);
