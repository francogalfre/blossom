import { labelOfTool } from "../session/tool.ts";
import { fileNameOf } from "../text/file.ts";

export interface ExtensionTools {
  readonly commonNames: ReadonlyMap<string, string>;
  readonly files: ReadonlyMap<string, string>;
  readonly asking: ReadonlySet<string>;
}

export function labelOfExtensionTool(
  tools: ExtensionTools,
  toolName: string,
  path: string | undefined,
): string {
  const verb = tools.files.get(toolName);
  const fileName = verb === undefined || path === undefined ? undefined : fileNameOf(path);
  return fileName === undefined
    ? labelOfTool(tools.commonNames.get(toolName) ?? toolName)
    : `${verb} ${fileName}`;
}
