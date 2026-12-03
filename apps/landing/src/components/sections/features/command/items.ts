export type Item = {
  group: string;
  label: string;
  agent: string | null;
};

const items: readonly Item[] = [
  { group: "Waiting for you", label: "Which database do I use?", agent: "codex" },
  { group: "Waiting for you", label: "Run the test suite", agent: "claude" },
  { group: "Sessions", label: "Refactor the reducer", agent: "claude" },
  { group: "Sessions", label: "Fix the flaky notch tests", agent: "codex" },
  { group: "Tally", label: "Add one", agent: null },
];

export function searchItems(query: string): readonly Item[] {
  const normalized = query.trim().toLowerCase();

  if (normalized === "") {
    return items;
  }

  return items.filter(
    (item) =>
      item.label.toLowerCase().includes(normalized) ||
      item.group.toLowerCase().includes(normalized),
  );
}
