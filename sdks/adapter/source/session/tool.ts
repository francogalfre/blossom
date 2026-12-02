import { shortLine } from "../text/line.ts";

const longestToolName = 40;
const prefixesOfServerTools = ["mcp__", "MCP:"];
const separatorOfServerTools = /__|:/u;
const wordsBetweenWords = /[\s_-]/gu;

const labelsOfCommonTools = new Map([
  ["bash", "Running a command"],
  ["shell", "Running a command"],
  ["runterminalcmd", "Running a command"],
  ["read", "Reading a file"],
  ["readfile", "Reading a file"],
  ["view", "Reading a file"],
  ["edit", "Editing a file"],
  ["editfile", "Editing a file"],
  ["multiedit", "Editing a file"],
  ["strreplace", "Editing a file"],
  ["applypatch", "Editing a file"],
  ["patch", "Editing a file"],
  ["write", "Writing a file"],
  ["create", "Writing a file"],
  ["delete", "Deleting a file"],
  ["deletefile", "Deleting a file"],
  ["grep", "Searching the code"],
  ["search", "Searching the code"],
  ["codebasesearch", "Searching the code"],
  ["glob", "Finding files"],
  ["globfilesearch", "Finding files"],
  ["ls", "Listing a folder"],
  ["list", "Listing a folder"],
  ["listdir", "Listing a folder"],
  ["webfetch", "Fetching a page"],
  ["fetch", "Fetching a page"],
  ["websearch", "Searching the web"],
  ["task", "Running a subagent"],
  ["agent", "Running a subagent"],
  ["todowrite", "Updating the plan"],
  ["todoread", "Reading the plan"],
  ["question", "Asking a question"],
  ["askuserquestion", "Asking a question"],
  ["skill", "Using a skill"],
]);

export function labelOfTool(toolName: string): string {
  const prefix = prefixesOfServerTools.find((candidate) => toolName.startsWith(candidate));
  const name =
    prefix === undefined
      ? toolName
      : toolName.slice(prefix.length).split(separatorOfServerTools)[0];
  const common =
    prefix === undefined
      ? labelsOfCommonTools.get(toolName.toLowerCase().replace(wordsBetweenWords, ""))
      : undefined;
  const shown = name === undefined ? undefined : shortLine(name, longestToolName);
  return common ?? (shown === undefined ? "Using a tool" : `Using ${shown}`);
}
