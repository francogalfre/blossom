export interface HookDecision {
  hookSpecificOutput: {
    decision: { behavior: "allow" } | { behavior: "deny"; message: string };
  };
}

export function allow(): HookDecision {
  return { hookSpecificOutput: { decision: { behavior: "allow" } } };
}

export function deny(message: string): HookDecision {
  return { hookSpecificOutput: { decision: { behavior: "deny", message } } };
}
