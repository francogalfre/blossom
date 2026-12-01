import { expect, test } from "bun:test";
import { isSecureWebPage } from "../source/browser.ts";
import { CommandFailure } from "../source/command/failure.ts";
import { GitHubCommand } from "../source/command/runner.ts";
import { isRepository } from "../source/repository.ts";

test("a gh that is not signed in says how to sign in", () => {
  expect(
    new CommandFailure(4, "To get started with GitHub CLI, please run:  gh auth login\n").message,
  ).toBe("gh is not signed in to github, run gh auth login");
});

test("any other failure of gh gives its first line and skips the hints", () => {
  expect(
    new CommandFailure(
      1,
      "hint: try this\n    gh event listen\nHTTP 404: Not Found (https://api.github.com/repos/a/b)\n",
    ).message,
  ).toBe("gh ended with code 1: HTTP 404: Not Found (https://api.github.com/repos/a/b)");
  expect(new CommandFailure(2, "").message).toBe("gh ended with code 2: no message");
});

test("the command prints what the program printed and fails with its exit code", async () => {
  const command = new GitHubCommand("/bin/sh");

  expect(await command.run(["-c", "printf '[]'; printf 'hint: noise' >&2"])).toBe("[]");
  await expect(command.run(["-c", "exit 4"])).rejects.toThrow("gh is not signed in");
  await expect(command.run(["-c", 'test -z "$GH_PROMPT_DISABLED" || exit 1'])).rejects.toThrow(
    "code 1",
  );
});

test("the command never reads the input of the adapter", async () => {
  const command = new GitHubCommand("/bin/sh");

  expect(await command.run(["-c", "cat"])).toBe("");
});

test("a repository is an owner and a name, with a host before them or not", () => {
  for (const repository of ["galfrevn/blossom", "oven-sh/bun", "github.example.com/team/app.js"]) {
    expect(isRepository(repository)).toBe(true);
  }
  for (const text of [
    "",
    "blossom",
    "a/..",
    "a/.",
    "../b/c",
    "-R/x",
    "--repo=a/b",
    "a/b/c/d",
    "a b/c",
    "a/b;rm",
  ]) {
    expect(isRepository(text)).toBe(false);
  }
});

test("only a secure web page is opened in the browser", () => {
  expect(isSecureWebPage("https://github.com/vercel/next.js/actions/runs/46136047985")).toBe(true);
  for (const address of [
    "http://github.com",
    "file:///etc/passwd",
    "https:///x",
    "https://a b",
    "-a Calculator",
  ]) {
    expect(isSecureWebPage(address)).toBe(false);
  }
});
