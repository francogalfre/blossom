import { agents } from "@/lib/data/adapters";
import { cacheLife } from "next/cache";
import { questionsFor } from "@/lib/data/questions";
import { getLatestRelease, releaseDate } from "@/lib/github";
import { adapterDirectoryEntries, docsSource } from "@/lib/docs/source";
import { repository } from "@/lib/links";
import { siteName, siteUrl } from "@/lib/seo/site";

const features = [
  "Shows running coding agents as tiles next to the notch and says when a session is done, fails or needs you.",
  "Opens permission requests and questions in the notch without taking the keyboard, for the agents whose adapter supports answering.",
  "Lists every session by agent or project, and gathers what needs you in one list.",
  "Shows runs of GitHub Actions, with their jobs as stages.",
  "Runs plugins written in Rust, AssemblyScript or JavaScript in a sandbox, with network and file access off until you grant it.",
  "Opens a command bar with a global shortcut, Option Space by default.",
];

function link(title: string, url: string, description: string | undefined): string {
  return `- [${title}](${siteUrl}${url}.md)${description ? `: ${description}` : ""}`;
}

async function buildIndex(): Promise<string> {
  "use cache";
  cacheLife("release");

  const release = await getLatestRelease();

  const guides = adapterDirectoryEntries.map((entry) =>
    link(entry.title, `/docs/adapters/${entry.identifier}`, entry.description),
  );
  const pages = docsSource
    .getPages()
    .filter((page) => !page.url.startsWith("/docs/adapters"))
    .map((page) => link(page.data.title, page.url, page.data.description));

  return [
    `# ${siteName}`,
    "",
    `> ${siteName} is a free, open source (MIT) Mac app that turns the MacBook notch into a control center for AI coding agents, CI pipelines and plugins. It works with ${agents.length} coding agents, including Claude Code, Codex, Gemini CLI, Cursor CLI and OpenCode, and has no telemetry.`,
    "",
    release
      ? `Status: Blossom ${release.version} was released on ${releaseDate(release)}. Install it with Homebrew, brew install galfrevn/blossom/blossom, or download it from ${siteUrl}/download. Several adapters were not run against the real tool yet; the guide of each adapter says how far it was tried.`
      : "Status: pre-release. Until the first release is published, Blossom is built from source. Several adapters were not run against the real tool yet; the guide of each adapter says how far it was tried.",
    "",
    "Requirements: a Mac with Apple silicon and macOS 14 or later. Linux and Windows come next.",
    "",
    "## What it does",
    "",
    ...features.map((feature) => `- ${feature}`),
    "",
    "## Questions",
    "",
    ...questionsFor(release).flatMap((item) => [`### ${item.question}`, "", item.answer, ""]),
    "## Agents",
    "",
    ...guides,
    "",
    "## Documentation",
    "",
    ...pages,
    "",
    "## Optional",
    "",
    `- [Full documentation](${siteUrl}/llms-full.txt): every page of the documentation in one file`,
    `- [Source code](${repository}): the repository on GitHub, MIT`,
    `- [Download](${siteUrl}/download)`,
  ].join("\n");
}

export async function GET() {
  return new Response(await buildIndex(), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
