import { labelOfTool } from "../session/tool.ts";
import { fileNameOf } from "../text/file.ts";
import { shortLine } from "../text/line.ts";
import { isRecord } from "../value/record.ts";
import type { AgentTools } from "./tools.ts";

const longestLabel = 80;

export function labelOfToolCall(tools: AgentTools, toolName: string, toolInput: unknown): string {
  const fileTool = tools.files.get(toolName);
  if (fileTool !== undefined) {
    const fileName = textIn(toolInput, fileTool.field, fileNameOf);
    return fileName === undefined ? fileTool.withoutAName : `${fileTool.verb} ${fileName}`;
  }
  const withoutADescription = tools.described.get(toolName);
  if (withoutADescription !== undefined) {
    return (
      textIn(toolInput, "description", (text) => shortLine(text, longestLabel)) ??
      withoutADescription
    );
  }
  return tools.plain.get(toolName) ?? labelOfTool(toolName);
}

function textIn(
  toolInput: unknown,
  field: string,
  shown: (text: string) => string | undefined,
): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? shown(value) : undefined;
}
