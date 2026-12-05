import { ChevronRight, Columns2, Ellipsis, FileCode, X } from "lucide-react";
import type { DemoState } from "./state";
import { type DiffLine, stories } from "./story";
import { Terminal } from "./terminal";

type FileState = "untouched" | "pending" | "applied" | "kept";

const lineColors = {
  context: "text-ink",
  removed: "bg-removed-surface text-removed",
  added: "bg-added-surface text-added",
};

const notes: Record<FileState, string> = {
  untouched: "Run Claude Code to edit this file",
  pending: "Claude Code proposes this edit. It waits in the notch.",
  applied: "Allowed from the notch",
  kept: "Rejected from the notch. The file is unchanged.",
};

const breadcrumbs = ["blossom", "crates", "domain", "session"];

const keywords = new Set(["pub", "fn", "let", "mut", "impl", "match", "self", "use"]);

const editStory = stories[0];
const editPhase = editStory?.phases.find((phase) => phase.kind === "request");
const editLines: readonly DiffLine[] =
  editPhase?.kind === "request" && editPhase.request.kind === "edit" ? editPhase.request.lines : [];

const restOfFile: readonly DiffLine[] = [
  "",
  "pub fn attention(of sessions: &[Session]) -> Vec<&Session> {",
  "    let mut ordered: Vec<&Session> = sessions.iter().collect();",
  "    ordered.sort_by_key(|session| session.status.rank());",
  "    ordered",
  "}",
  "",
  "impl Status {",
  "    pub fn rank(&self) -> u8 {",
  "        match self {",
  "            Status::NeedsYou => 0,",
  "            Status::Failed => 1,",
  "            Status::Completed => 2,",
  "            Status::Working => 3,",
  "        }",
  "    }",
  "}",
].map((text, index) => ({ kind: "context", number: 47 + index, text }));

function fileState(state: DemoState): FileState {
  const session = state.sessions.find((candidate) => candidate.story === editStory);
  if (session === undefined) {
    return "untouched";
  }
  if (session.request?.kind === "edit") {
    return "pending";
  }
  const answer = session.output.find((line) => line.endsWith("in the notch"));
  if (answer === undefined) {
    return "untouched";
  }
  return answer.startsWith("allowed") ? "applied" : "kept";
}

function shownLines(file: FileState): readonly DiffLine[] {
  if (file === "pending") {
    return editLines;
  }
  const kept = file === "applied" ? "added" : "removed";
  return editLines
    .filter((line) => line.kind === "context" || line.kind === kept)
    .map((line) => ({
      ...line,
      kind: file === "applied" && line.kind === "added" ? "added" : "context",
    }));
}

function colorOf(word: string): string {
  if (keywords.has(word)) {
    return "text-syntax-keyword";
  }
  return /^[A-Z]/.test(word) ? "text-syntax-type" : "";
}

function Highlighted({ text }: { text: string }) {
  return text.split(/(\w+)/).map((part, index) => {
    const color = colorOf(part);
    return color === "" ? (
      part
    ) : (
      <span key={`${index} ${part}`} className={color}>
        {part}
      </span>
    );
  });
}

export function Editor({ state }: { state: DemoState }) {
  const file = fileState(state);
  const fileName = editStory?.file.split("/").at(-1);
  return (
    <div className="flex min-h-0 flex-col overflow-hidden">
      <div className="flex h-9 shrink-0 items-stretch border-b border-line-subtle bg-card">
        <span className="flex items-center gap-2 border-r border-line-subtle bg-surface px-3.5 text-product-large text-ink italic">
          <FileCode aria-hidden="true" className="size-3.5 text-syntax-keyword" />
          {fileName}
          <X aria-hidden="true" className="size-3.5 text-ink-tertiary" />
        </span>
        <span
          aria-hidden="true"
          className="ml-auto flex items-center gap-3 px-3.5 text-ink-tertiary"
        >
          <Columns2 className="size-4" />
          <Ellipsis className="size-4" />
        </span>
      </div>
      <div className="flex shrink-0 items-center gap-1 px-3.5 py-1.5 text-product text-ink-tertiary">
        {breadcrumbs.map((crumb) => (
          <span key={crumb} className="flex items-center gap-1 max-sm:hidden">
            {crumb}
            <ChevronRight aria-hidden="true" className="size-3" />
          </span>
        ))}
        <span className="text-ink-secondary">{fileName}</span>
        <span
          className={`ml-auto truncate pl-3 ${file === "pending" ? "text-accent" : "text-ink-tertiary"}`}
        >
          {notes[file]}
        </span>
      </div>
      <div className="min-h-0 flex-1 overflow-hidden pb-2 font-mono text-product">
        {[...shownLines(file), ...restOfFile].map((line) => (
          <p
            key={`${line.number} ${line.kind}`}
            className={`flex gap-4 px-3.5 py-0.5 transition-colors duration-500 ${lineColors[line.kind]}`}
          >
            <span className="w-5 shrink-0 text-right tabular-nums text-ink-tertiary">
              {line.number}
            </span>
            <span className="truncate whitespace-pre">
              {line.kind === "context" ? <Highlighted text={line.text} /> : line.text}
            </span>
          </p>
        ))}
      </div>
      <Terminal state={state} />
    </div>
  );
}
