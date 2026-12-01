import { type AdapterManifest, type Host, serve } from "@blossom/adapter";
import { openInBrowser } from "./browser.ts";
import { findGitHubCommand, GitHubCommand } from "./command/runner.ts";
import { isRepository } from "./repository.ts";
import { RepositoryWatcher, serviceIdentifier } from "./watcher.ts";

const millisecondsBetweenPolls = 60_000;

const manifest: AdapterManifest = {
  displayName: "GitHub Actions",
  agents: [
    {
      agentId: serviceIdentifier,
      displayName: "GitHub Actions",
      colors: { background: "#2088ff", foreground: "#ffffff" },
      logo: { catalog: "actions" },
    },
  ],
};

async function watch(host: Host, repositories: string[]): Promise<void> {
  for (const refused of repositories.filter((repository) => !isRepository(repository))) {
    console.error(`actions adapter: ${refused} is not a repository written as owner/name`);
  }
  const accepted = repositories.filter(isRepository);
  if (accepted.length === 0) {
    console.error(
      "actions adapter: no repository to watch; name one as owner/name in its arguments",
    );
    return;
  }
  const program = findGitHubCommand();
  if (program === undefined) {
    console.error(
      "actions adapter: gh was not found; install the github cli and run gh auth login",
    );
    return;
  }

  const command = new GitHubCommand(program);
  const watched = accepted.map((repository) => ({
    repository,
    watcher: new RepositoryWatcher(repository, host, command, openInBrowser),
  }));
  const lastFailures = new Map<string, string>();
  for (;;) {
    for (const { repository, watcher } of watched) {
      try {
        await watcher.poll();
        lastFailures.delete(repository);
      } catch (error) {
        const failure = error instanceof Error ? error.message : String(error);
        if (lastFailures.get(repository) !== failure) {
          lastFailures.set(repository, failure);
          console.error(`actions adapter: cannot read the runs of ${repository}. ${failure}`);
        }
      }
    }
    await Bun.sleep(millisecondsBetweenPolls);
  }
}

await serve(manifest, (host) => void watch(host, process.argv.slice(2)));
