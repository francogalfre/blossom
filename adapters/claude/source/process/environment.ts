const variablesOfASession = [
  "CLAUDE_CODE_ENTRYPOINT",
  "CLAUDECODE",
  "CLAUDE_CODE_SSE_PORT",
  "CLAUDE_PROJECT_DIR",
];

export function environmentOutsideASession(environment: NodeJS.ProcessEnv): NodeJS.ProcessEnv {
  const outside = { ...environment };
  for (const variable of variablesOfASession) {
    delete outside[variable];
  }
  return outside;
}
