import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

interface Definition {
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

interface Contract {
  $defs: Record<string, Definition>;
  hostFunctions: Record<string, { output: Definition }>;
}

type Shape =
  | { kind: "text"; isNullable: boolean; fallback: string }
  | { kind: "number"; type: string; isNullable: boolean; fallback: number }
  | { kind: "boolean" }
  | { kind: "list"; item: Shape }
  | { kind: "map" }
  | { kind: "record"; name: string; isNullable: boolean }
  | { kind: "choice"; name: string; isNullable: boolean };

interface Field {
  name: string;
  shape: Shape;
  isRequired: boolean;
  isSkippedWhenEmpty: boolean;
  maximumLength: number | undefined;
  maximumCount: number | undefined;
}

const sdkFolder = resolve(import.meta.dir, "..");
const contractFile = join(sdkFolder, "..", "..", "crates", "protocol", "generated", "plugin.json");
const generatedFolder = join(sdkFolder, "generated");
const integerTypes: Record<string, string> = {
  uint16: "u16",
  uint32: "u32",
  uint64: "u64",
  int32: "i32",
};

const contract = JSON.parse(readFileSync(contractFile, "utf8")) as Contract;
const classNames = new Map<string, string>(Object.keys(contract.$defs).map((name) => [name, name]));
for (const [hostFunction, { output }] of Object.entries(contract.hostFunctions)) {
  classNames.set(referenced(output), `${capitalized(hostFunction)}Reply`);
}

function capitalized(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function camelCased(text: string): string {
  return text.replaceAll(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
}

function referenced(definition: Definition): string {
  const reference = definition.$ref;
  if (reference === undefined) {
    throw new Error(`expected a reference, found ${JSON.stringify(definition)}`);
  }
  return reference.replace("#/$defs/", "");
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

function types(definition: Definition): string[] {
  const type = definition.type;
  return type === undefined ? [] : Array.isArray(type) ? type : [type];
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

function typeOf(shape: Shape): string {
  switch (shape.kind) {
    case "text":
      return shape.isNullable ? "string | null" : "string";
    case "number":
      return shape.type;
    case "boolean":
      return "boolean";
    case "list":
      return `Array<${typeOf(shape.item)}>`;
    case "map":
      return "Map<string, string>";
    case "record":
      return shape.isNullable ? `${shape.name} | null` : shape.name;
    case "choice":
      return shape.isNullable ? "string | null" : "string";
  }
}

function fallbackOf(shape: Shape): string {
  switch (shape.kind) {
    case "text":
      return shape.isNullable ? "null" : JSON.stringify(shape.fallback);
    case "number":
      return String(shape.fallback);
    case "boolean":
      return "false";
    case "list":
      return `new ${typeOf(shape)}()`;
    case "map":
      return "new Map<string, string>()";
    case "record":
      return shape.isNullable ? "null" : `new ${shape.name}()`;
    case "choice":
      return shape.isNullable ? "null" : '""';
  }
}

function presence(field: Field): string {
  return `has${capitalized(field.name)}`;
}

function declarations(fields: Field[]): string[] {
  return fields.flatMap((field) => {
    const declared = [`  ${field.name}: ${typeOf(field.shape)} = ${fallbackOf(field.shape)};`];
    if (field.shape.kind === "number" && field.shape.isNullable) {
      declared.push(`  ${presence(field)}: boolean = false;`);
    }
    return declared;
  });
}

function limits(fields: Field[]): string[] {
  return fields.flatMap((field) => [
    ...(field.maximumLength === undefined
      ? []
      : [
          `  static readonly maximum${capitalized(field.name)}Length: i32 = ${field.maximumLength};`,
        ]),
    ...(field.maximumCount === undefined
      ? []
      : [`  static readonly maximum${capitalized(field.name)}Count: i32 = ${field.maximumCount};`]),
  ]);
}

function writing(shape: Shape, value: string): string {
  switch (shape.kind) {
    case "text":
    case "choice":
      return `writer.string(${value});`;
    case "number":
      return shape.type.startsWith("u")
        ? `writer.natural(<u64>${value});`
        : `writer.whole(<i64>${value});`;
    case "boolean":
      return `writer.boolean(${value});`;
    case "map":
      return `writer.map(${value});`;
    case "record":
      return `${value}.encode(writer);`;
    case "list":
      if (shape.item.kind === "text") {
        return `writer.strings(${value});`;
      }
      return [
        "writer.openItems();",
        `    for (let index = 0; index < ${value}.length; index++) {`,
        `      ${writing(shape.item, `${value}[index]`)}`,
        "    }",
        "    writer.closeItems();",
      ].join("\n");
  }
}

function encoding(field: Field): string[] {
  const local = `${field.name}Value`;
  const shape = field.shape;
  const isNullable =
    (shape.kind === "text" || shape.kind === "record" || shape.kind === "choice") &&
    shape.isNullable;
  if (isNullable) {
    return [
      `    const ${local} = this.${field.name};`,
      `    if (${local} !== null) {`,
      `      writer.name(${JSON.stringify(field.name)});`,
      `      ${writing(shape, local).replaceAll("\n", "\n  ")}`,
      "    }",
    ];
  }
  if (shape.kind === "number" && shape.isNullable) {
    return [
      `    if (this.${presence(field)}) {`,
      `      writer.name(${JSON.stringify(field.name)});`,
      `      ${writing(shape, `this.${field.name}`)}`,
      "    }",
    ];
  }
  const written = [
    `    writer.name(${JSON.stringify(field.name)});`,
    `    ${writing(shape, `this.${field.name}`)}`,
  ];
  if (field.isSkippedWhenEmpty && (shape.kind === "list" || shape.kind === "map")) {
    const size = shape.kind === "list" ? "length" : "size";
    return [
      `    if (this.${field.name}.${size} > 0) {`,
      ...written.map((line) => `  ${line.replaceAll("\n", "\n  ")}`),
      "    }",
    ];
  }
  return written;
}

function reading(shape: Shape, source: string, target: string): string[] {
  switch (shape.kind) {
    case "text":
      return [`const ${target} = ${source}.string();`, `if (${target} === null) return null;`];
    case "choice":
      return [
        `const ${target} = ${source}.string();`,
        `if (${target} === null || !${shape.name}.includes(${target})) return null;`,
      ];
    case "number": {
      const isNatural = shape.type.startsWith("u");
      const read = `${source}.${isNatural ? "natural" : "whole"}()`;
      return [
        `if (!${source}.${isNatural ? "isNatural" : "isWhole"}()) return null;`,
        ...(shape.type === "u64"
          ? []
          : [
              `if (${read} < <${isNatural ? "u64" : "i64"}>${shape.type}.MIN_VALUE || ${read} > <${isNatural ? "u64" : "i64"}>${shape.type}.MAX_VALUE) return null;`,
            ]),
        `const ${target} = <${shape.type}>${read};`,
      ];
    }
    case "boolean":
      return [
        `if (${source}.kind != JsonKind.Boolean) return null;`,
        `const ${target} = ${source}.isTrue;`,
      ];
    case "record":
      return [
        `const ${target} = ${shape.name}.decode(${source});`,
        `if (${target} === null) return null;`,
      ];
    case "map":
      return [
        `if (${source}.kind != JsonKind.Fields) return null;`,
        `const ${target} = new Map<string, string>();`,
        `for (let index = 0; index < ${source}.names.length; index++) {`,
        `  const entry = ${source}.values[index].string();`,
        "  if (entry === null) return null;",
        `  ${target}.set(${source}.names[index], entry);`,
        "}",
      ];
    case "list":
      return [
        `if (${source}.kind != JsonKind.Items) return null;`,
        `const ${target} = new ${typeOf(shape)}();`,
        `for (let ${target}Index = 0; ${target}Index < ${source}.items.length; ${target}Index++) {`,
        ...reading(shape.item, `${source}.items[${target}Index]`, `${target}Item`).map(
          (line) => `  ${line}`,
        ),
        `  ${target}.push(${target}Item);`,
        "}",
      ];
  }
}

function decoding(field: Field, target: string): string[] {
  const source = `${field.name}Field`;
  const decoded = `${field.name}Decoded`;
  const shape = field.shape;
  const isNullable = "isNullable" in shape && shape.isNullable;
  const absent = field.isRequired ? ["    return null;"] : [];
  const assigned = [`${target}.${field.name} = ${decoded};`];
  if (shape.kind === "number" && shape.isNullable) {
    assigned.push(`${target}.${presence(field)} = true;`);
  }
  return [
    `    const ${source} = value.field(${JSON.stringify(field.name)});`,
    `    if (${source} === null) {`,
    ...absent,
    `    } else if (${source}.kind == JsonKind.Null) {`,
    isNullable ? `      ${target}.${field.name} = ${fallbackOf(shape)};` : "      return null;",
    "    } else {",
    ...reading(shape, source, decoded).map((line) => `      ${line}`),
    ...assigned.map((line) => `      ${line}`),
    "    }",
  ];
}

function encoder(fields: Field[], prefix: string[]): string[] {
  return [
    "  encode(writer: JsonWriter): void {",
    "    writer.openFields();",
    ...prefix,
    ...fields.flatMap(encoding),
    "    writer.closeFields();",
    "  }",
  ];
}

function record(name: string, definition: Definition): string[] {
  const fields = fieldsOf(definition, []);
  return [
    `export class ${className(name)} {`,
    ...limits(fields),
    ...declarations(fields),
    "",
    ...encoder(fields, []),
    "",
    `  static decode(value: JsonValue | null): ${className(name)} | null {`,
    "    if (value === null || value.kind != JsonKind.Fields) return null;",
    `    const decoded = new ${className(name)}();`,
    ...fields.flatMap((field) => decoding(field, "decoded")),
    "    return decoded;",
    "  }",
    "}",
  ];
}

function discriminatorOf(variants: Definition[]): string | undefined {
  const first = variants[0]?.properties ?? {};
  return Object.keys(first).find((property) =>
    variants.every((variant) => variant.properties?.[property]?.const !== undefined),
  );
}

function tagged(name: string, variants: Definition[], discriminator: string): string[] {
  const fieldsByVariant = variants.map((variant) => ({
    tag: variant.properties?.[discriminator]?.const ?? "",
    fields: fieldsOf(variant, [discriminator]),
  }));
  const fields = new Map<string, Field>();
  for (const { fields: variantFields } of fieldsByVariant) {
    for (const field of variantFields) {
      const known = fields.get(field.name);
      if (known !== undefined && JSON.stringify(known.shape) !== JSON.stringify(field.shape)) {
        throw new Error(`${name}.${field.name} has two shapes`);
      }
      fields.set(field.name, field);
    }
  }
  return [
    `export class ${name} {`,
    ...limits([...fields.values()]),
    `  ${discriminator}: string = "";`,
    ...declarations([...fields.values()]),
    "",
    ...fieldsByVariant.flatMap(({ tag, fields: variantFields }) => [
      `  static ${camelCased(tag)}(${variantFields.map((field) => `${field.name}: ${typeOf(field.shape)}`).join(", ")}): ${name} {`,
      `    const made = new ${name}();`,
      `    made.${discriminator} = ${JSON.stringify(tag)};`,
      ...variantFields.map((field) => `    made.${field.name} = ${field.name};`),
      "    return made;",
      "  }",
      "",
    ]),
    "  encode(writer: JsonWriter): void {",
    "    writer.openFields();",
    `    writer.name(${JSON.stringify(discriminator)});`,
    `    writer.string(this.${discriminator});`,
    ...fieldsByVariant.flatMap(({ tag, fields: variantFields }) => [
      `    if (this.${discriminator} == ${JSON.stringify(tag)}) {`,
      ...variantFields.flatMap(encoding).map((line) => `  ${line}`),
      "    }",
    ]),
    "    writer.closeFields();",
    "  }",
    "",
    `  static decode(value: JsonValue | null): ${name} | null {`,
    "    if (value === null || value.kind != JsonKind.Fields) return null;",
    `    const tagField = value.field(${JSON.stringify(discriminator)});`,
    "    if (tagField === null) return null;",
    "    const tag = tagField.string();",
    "    if (tag === null) return null;",
    `    const decoded = new ${name}();`,
    `    decoded.${discriminator} = tag;`,
    ...fieldsByVariant.flatMap(({ tag, fields: variantFields }) => [
      `    if (tag == ${JSON.stringify(tag)}) {`,
      ...variantFields.flatMap((field) => decoding(field, "decoded")).map((line) => `  ${line}`),
      "      return decoded;",
      "    }",
    ]),
    "    return null;",
    "  }",
    "}",
  ];
}

function keyed(name: string, variants: Definition[]): string[] {
  const fields = variants.flatMap((variant) =>
    fieldsOf(variant, []).map((field) => ({
      ...field,
      shape: { ...field.shape, isNullable: true } as Shape,
      isRequired: false,
    })),
  );
  return [
    `export class ${className(name)} {`,
    ...limits(fields),
    ...declarations(fields),
    "",
    ...fields.flatMap((field) => [
      `  static ${field.name}(${field.name}: ${typeOf({ ...field.shape, isNullable: false } as Shape)}): ${className(name)} {`,
      `    const made = new ${className(name)}();`,
      `    made.${field.name} = ${field.name};`,
      "    return made;",
      "  }",
      "",
    ]),
    ...encoder(fields, []),
    "",
    `  static decode(value: JsonValue | null): ${className(name)} | null {`,
    "    if (value === null || value.kind != JsonKind.Fields || value.names.length != 1) return null;",
    `    const decoded = new ${className(name)}();`,
    ...fields.flatMap((field) => decoding(field, "decoded")),
    "    return decoded;",
    "  }",
    "}",
  ];
}

function choice(name: string, values: string[]): string[] {
  return [
    `export namespace ${name} {`,
    ...values.map(
      (value) => `  export const ${camelCased(value)}: string = ${JSON.stringify(value)};`,
    ),
    "",
    "  export function includes(value: string): boolean {",
    `    return ${values.map((value) => `value == ${JSON.stringify(value)}`).join(" || ")};`,
    "  }",
    "}",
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

const source = [
  'import { JsonKind } from "../assembly/json/kind";',
  'import { JsonValue } from "../assembly/json/value";',
  'import { JsonWriter } from "../assembly/json/writer";',
  "",
  ...Object.entries(contract.$defs)
    .toSorted(([first], [second]) => first.localeCompare(second))
    .flatMap(([name, definition]) => [...generated(name, definition), ""]),
].join("\n");

mkdirSync(generatedFolder, { recursive: true });
writeFileSync(join(generatedFolder, "contract.ts"), source);
