import { isRecord } from "../value/record.ts";

export interface SuggestedRule {
  rules: ToolRule[];
}

interface ToolRule {
  toolName: string;
  ruleContent: string;
}

export function readSuggestedRule(permissionSuggestions: unknown): SuggestedRule | undefined {
  if (!Array.isArray(permissionSuggestions)) {
    return undefined;
  }
  const suggestion: unknown = permissionSuggestions.find(addsRulesThatAllow);
  if (!isRecord(suggestion) || !Array.isArray(suggestion.rules) || suggestion.rules.length === 0) {
    return undefined;
  }
  const rules = suggestion.rules.map(readToolRule);
  return rules.every((rule) => rule !== undefined) ? { rules } : undefined;
}

function addsRulesThatAllow(permissionSuggestion: unknown): boolean {
  return (
    isRecord(permissionSuggestion) &&
    permissionSuggestion.type === "addRules" &&
    permissionSuggestion.behavior === "allow"
  );
}

const fieldsOfAToolRule = new Set(["toolName", "ruleContent"]);
const nameOfOneTool = /^[\w.-]+$/u;
const charactersThatNameNothing = /[*:\s\p{C}]/gu;

function readToolRule(rule: unknown): ToolRule | undefined {
  if (!isRecord(rule) || typeof rule.toolName !== "string" || !nameOfOneTool.test(rule.toolName)) {
    return undefined;
  }
  if (!Object.keys(rule).every((field) => fieldsOfAToolRule.has(field))) {
    return undefined;
  }
  return typeof rule.ruleContent === "string" && namesSomething(rule.ruleContent)
    ? { toolName: rule.toolName, ruleContent: rule.ruleContent }
    : undefined;
}

function namesSomething(ruleContent: string): boolean {
  return ruleContent.replace(charactersThatNameNothing, "") !== "";
}
