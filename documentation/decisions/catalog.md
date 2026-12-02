# The catalog is static files, signed in continuous integration when a change is merged into `main`

**Status:** accepted. Revised in December 2026: the catalog was signed and deployed by hand on the maintainer's Mac; it is now signed and deployed by continuous integration once a pull request is merged. "Publishing on merge" below records the change, what it gave up and why.

## Context

Until now a user added a plugin by building it and picking its `.wasm` file. A catalog lets a user add a plugin of this repository from the Plugins pane of settings, which means Blossom runs code it downloaded. That is the point where a project of this kind is compromised: the sandbox and the permissions, off until the user grants them, bound what a bad plugin does once it runs, but whoever controls the host of the catalog or its name in the DNS must not be able to change what users add. "Publishing the index" in [../roadmap/plugins.md](../roadmap/plugins.md) specified the outline; [../roadmap/catalog.md](../roadmap/catalog.md) completes it, with the format, the commands, the workflow, what Blossom checks, the threats with their tests and the steps only the maintainer can take. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

**What is trusted.** A module is trusted only through an index that names its hash, and an index only through an Ed25519 signature of its exact bytes by a key whose public half is compiled into Blossom. Blossom trusts nothing else: not the host that serves the files, not `https`, not the DNS. The private key is a secret of the environment `catalog` of this repository, which only a run on `main` can read, so what is merged into `main` is what gets signed: the review of the pull request is the human check before a signature.

**Where plugins come from.** A plugin enters the catalog only through a pull request that adds its folder under `plugins/` of this repository: its source, its README with every section, the battery of rules every plugin passes and a review by the maintainer, as "Contributing a plugin" in [../plugins.md](../plugins.md) says. There are no submissions by any other way, no accounts and no upload of a binary: the module published is always built from the code merged in `main`.

**What is published.** Static files, and nothing that runs on a server:

- `index.json`, the index: the version of its format, a `sequence` that grows with every publication, the commit it was built from, one entry per plugin, and `revoked`, every module withdrawn.
- `index.sig`, 128 lowercase hexadecimal characters: the Ed25519 signature of the bytes of `index.json`. The roadmap named it `index.json.sig`; one dot keeps it within the rule of names.
- `modules/<identifier>/<version>.wasm`, one module per plugin and version, or `modules/<identifier>/<version>.js` for a plugin in JavaScript, which the `kind` of its entry says. A version once published never changes.

**Where it is served.** GitHub Pages of this repository, at `https://galfrevn.github.io/blossom/`, deployed by the workflow with the official actions of Pages: no function, no build by Pages, no database and no other account or secret. The site holds exactly the files the last signed index names, and nothing else: a version the index no longer names leaves the site with the publication that drops it. The root answers 404: there is no page to browse; plugins are browsed and added only in settings. No API and no separate storage of objects are needed: the whole catalog is a few megabytes that change only when a merge changes a plugin or an adapter, every file is either signed or named by a signed hash, and a static host can be replaced by any other without changing what Blossom trusts.

**Built, signed and deployed on merge.** `.github/workflows/catalog.yml` runs on every push to `main` that can change the catalog, in four jobs that each hold only what they need:

1. **build**, on macOS, with no secret: fetches the index and the signature published, checks them with the keys Blossom ships, and runs `bun run catalog build`, which builds every plugin listed in `plugins/index.json` from the clean checkout, optimized for `wasm32-unknown-unknown` with the paths of the machine taken out, or with the `build` script of a plugin in AssemblyScript or JavaScript, runs its tests and the battery on the exact bytes it publishes, packs every adapter, continues the `sequence` of what is published, refuses to give a published version other bytes or to drop a revocation, and writes the folder with no signature. When the folder lists the same plugins, adapters and revocations as the index published, it writes nothing, and nothing is signed or deployed.
2. **sign**, in the environment `catalog`: no checkout, no code of the repository and nothing built from it. It receives `index.json` alone, signs it with `openssl` of the runner image and the key of the secret, written into a folder only the job can read and deleted when the step ends, and hands back `index.sig`.
3. **verify**, with no secret: `bun run catalog verify` checks the signature with the keys Blossom ships and every file of the folder by its size and its hash, and refuses a file the index does not name.
4. **deploy**, with no key: the only job allowed to write to Pages, which publishes the folder verify checked.

A publication on `main` is never cancelled, and two never run at once. A pull request is never signed or deployed; the job `catalog` of the pipeline checks it against the catalog published, so a plugin or an adapter changed without a new version fails before it is merged.

**The record.** The catalog published is its own record: each build reads it from the address and checks its signature before it continues it. Each run keeps the folder it built as an artifact for 30 days, the index names the commit it was built from, and the deployments of Pages are listed in the repository. Nothing is committed after a publication.

**What Blossom does.** It reads the index only when the user opens the catalog in the Plugins pane or presses Refresh, from the one host compiled into it, over `https` with the usual validation, with no redirect, no cookie, no identifier and a fixed user agent; checks the signature, refuses an index whose `sequence` is lower than the highest it accepted and keeps that number in `state.json`, next to the configuration file; downloads a module only when the user adds it, refuses it unless its size and its hash are those of the index, puts it through the same inspection and description as a file, refuses it unless its manifest is the one the index described, and installs it off with nothing granted. Nothing happens in the background. An installed module whose hash an accepted index revokes is turned off, cannot be turned on, and says why. While nothing is published, the index answers 404 and the pane says so, as a fact and not as a failure.

**The keys.** The public key is a constant in `crates/infrastructure/src/catalog/keys.rs`, a list so that two keys are accepted while one replaces the other. While it holds the marker, Blossom says the catalog is not set up and reads nothing, and the check before deploying fails.

## Consequences

- The host and the DNS can make the catalog unavailable, or serve the last index the user already accepted again, but cannot make Blossom install a module the key did not sign, nor an index older than one it accepted or than the release it runs, nor turn a revoked module back on. A Blossom that never accepted the index that revokes a module can still be served an older signed index that lists it, back to the sequence its release names in `LOWEST_SEQUENCE`; raising that number at every release bounds it.
- Whoever can merge into `main`, or change the workflow there, can publish: the key signs whatever the build of `main` produced. The review of every pull request is the barrier, and the build prints what changes since the last publication. Whoever administers the repository can read the secret into a job of their own; that is the same set of people who could merge.
- The signing job runs no code of the repository and nothing it built, only two official actions pinned by commit, `base64`, `od` and `openssl` of the runner image, so a plugin, a test or a dependency of the repository never runs where the key is. A compromise of GitHub, of the runner image or of an action it runs can still read it.
- A stolen private key can sign anything until a release of Blossom stops accepting it. It is rotated as [../roadmap/catalog.md](../roadmap/catalog.md) describes.
- An index served again and again, the same the user already has, hides what was published after it. Blossom cannot tell without a date in the index and a clock it trusts; a date of expiry is specified and not built.
- A rebuild that gives a published version other bytes, after a change of the toolchain or of a dependency, fails the check of the pull request and, if merged anyway, the build of `main`: the plugin takes a new version.
- A merge that changes no plugin, adapter or revocation publishes nothing and keeps the `sequence`.
- A user who browsed before a publication and adds a version it no longer names gets a 404, and sees it after Refresh.
- Pages caches every file for ten minutes and its headers cannot be set: modules are not marked immutable, and the index and its signature can be up to ten minutes old in a cache between the user and GitHub. Blossom caches nothing, and an index with the signature of another one is refused, not trusted.
- Updating a plugin from the catalog replaces it like adding a file over it, off and with nothing granted, after the user saw what the new version asks for beyond the old.
- The catalog is browsed only in settings. Pages shows nothing at the root.
- Rejected: a server with an API, a database or storage of objects, which would add something to run, to secure and to pay for, and trust nothing more.
- Rejected: `https` alone as the guarantee, which trusts whoever controls the host or its certificate.
- Rejected: an address for each module in the index; Blossom builds it from the identifier and the version it checked, so the index cannot point anywhere else.

## Adapters

An adapter is a package, the format of [../architecture/adapters.md](../architecture/adapters.md): a manifest, one bundled file of JavaScript and the templates of its hooks. Blossom brings the adapters of this repository inside the app; the catalog serves their updates and the adapters of others, in the same format. An adapter is not sandboxed: it is a process with the rights of the user, which reads what the user can read and reaches the network, and its hooks run inside the tools of the user. Installing one from the network is running code nobody on the Mac reviewed, and the signature of the index is the only thing between the host and that code. So everything that holds for a plugin holds for an adapter, with no exception, and a few things more.

**Where adapters come from.** A pull request that adds or changes a folder under `adapters/` of this repository, reviewed by the maintainer with the list of "Contributing an adapter" in [../contributing.md](../contributing.md), more demanding than the one for a plugin. Merging it publishes it. The catalog publishes only what `bun run catalog build` packs from `main`, with the packager of the repository; the mock is never published. Blossom installs an adapter only from the catalog: there is no adding one from a file. A user who wants to run a program of their own writes its command in settings, which downloads nothing.

**What is published.** The index, at version 3, gains `adapters`, beside `plugins`: for each adapter its identifier, its version, the kind `adapter`, its name, its description, the tool it serves, its size, the SHA-256 of its manifest, which is the digest of the package, and for each template of hooks the file of the tool it goes into and its SHA-256, so the summary of the maintainer, the review and the pane see what an adapter touches. The files of a package are published under `adapters/<identifier>/<version>/`, its manifest, its `main.js` and `hooks/<name>.json`, and never change.

**What Blossom does.** It reads the adapters of the index with the index, under the same signature, `sequence` and revocations. It downloads a package only when the user presses Install or Update, from the address it builds from the identifier and the version it checked: the manifest first, refused unless its SHA-256 is the one of the entry, then each file the manifest names, refused unless it has the size and the SHA-256 the manifest gives, and the whole unless it adds up to the size of the entry. It writes the files into a new folder, reads the folder back with the reader every package goes through, refuses it unless the package is its entry, the same identifier, version, name, tool and hooks, and only then renames it into place. It never installs a version that is not newer than the one that runs, included or from the catalog, and offers no way to ask for an older one: going back is what happens by itself when a new version does not start.

**Updating.** Nothing updates by itself. The pane says that a newer version is in the catalog, which hooks it brings and whether they differ from those of the version that runs, and the user presses Update. The new version is installed beside the one that runs, which is kept, in `previous/`, and every adapter that runs that package starts again on the new one. Once it introduces itself, the version kept is deleted; when it stops before, the version kept comes back, the adapter starts again on it and the pane says which version did not start and why. A quit or a crash in between leaves both, and the next start tries the new version again; an installation cut before the rename leaves nothing that is read and is cleaned at the next start.

**Hooks.** Blossom never rewrites the hooks installed in the files of a tool. When the version that now runs brings other templates than the one before, the pane says that the hooks connected before are out of date, and the row of the agent offers Repair, which writes the hooks of the version that runs, with the same copy and atomic write as connecting, and clears the note.

**Removing.** Disconnecting an agent whose adapter came from the catalog takes its hooks out and its entry out of the configuration, as for one that came with Blossom; an adapter of the catalog that Blossom does not include can be removed from the list with Remove once it is off. Its package stays installed under `adapters/<identifier>/` of Blossom's folder, and its digest stays trusted under `catalog.installed` of `state.json`, so connecting it again needs nothing from the network. To remove it, quit Blossom and delete that folder; the digest left in `state.json` trusts only that exact manifest, and the list keeps the latest 64.

**Revocation.** A package whose digest an accepted index revokes, included in the app or from the catalog, stops at once, does not start again, and its row says why. The revocation is kept in `state.json`, next to the configuration file, so it holds after a restart without reading the catalog again.

### Consequences

- What reaches a user is what the key of the catalog signed and nothing else: the host and its name can withhold an update or serve the last index again, but cannot make Blossom run a package the key did not sign, nor an older version than the one that runs, nor bring a revoked one back. The key signs what is merged into `main`, so the review of the pull request is what stands before an adapter.
- A package that was signed and is malicious runs with the rights of the user until it is revoked and the user browses the catalog. The review is the barrier before the signature, and the reason it reads more than for a plugin.
- An update that starts but misbehaves afterwards is kept: going back is only for a version that does not introduce itself. The user can turn it off; an older version is not offered.
- Rejected: adding a package from a file, which would let anything the user is talked into run outside the sandbox with no review.
- Rejected: updating by itself, also for an included adapter.
- Rejected: installing an older version on request, which would let a user be talked into a version that was replaced for a reason; a revocation, not a downgrade, withdraws a bad version.
- Rejected: replacing the version that runs before the new one starts, which leaves nothing to go back to.
- Rejected: rewriting the hooks of a tool on update, which edits files of the user's tools without them asking.

## If the catalog ever accepts plugins built outside this repository

Not built, and not planned. It would need: a place to receive binaries and their source, which is storage of objects and accounts; a build by the project from the submitted source, reproducible so a reviewer can rebuild it, before anything is listed; a name space per author, so one author cannot take the identifier of another; the source repository and the commit of each entry in the index; a review of each version by the project; and probably a signature by the author under the maintainer's, so a compromise of either alone publishes nothing.

## Publishing on merge

Decided by the maintainer in December 2026, replacing "signed by hand, away from any automatic run".

**What was given up.** `bun run catalog sign` on the maintainer's Mac, with the key outside the repository and outside continuous integration: it built the catalog again, compared the record committed under `apps/catalog/published` with the last index signed with that key, showed what changed, and signed only once he typed the new `sequence`; he then verified, deployed with the command line of Vercel and committed the record. It kept the key off every runner, and put a person between a merge and a signature.

**Why.** Every merge that touched a plugin or an adapter waited on steps only he could take, on one machine, so the catalog lagged behind `main` and the record in the repository behind the catalog. The gain in safety was smaller than it looked: the build that preceded the signature ran the code of the repository, its dependencies and the tests of every plugin on his Mac, with the key reachable, so a merged commit could already read it; the person between a merge and a signature read the same change he had reviewed in the pull request. Signing in continuous integration keeps the review, which becomes the only human check, and moves the key to a job that runs nothing of the repository.

**What is accepted.** The key lives in a secret of GitHub. Whoever can merge into `main` or administer the repository can publish, and a compromise of GitHub, of the runner image of the signing job or of an action it uses can read the key. Blossom's checks do not change: an index still needs a signature by a key it ships, a newer `sequence` and every revocation kept. The mitigations are in [../roadmap/catalog.md](../roadmap/catalog.md), under "Threats".

**Why Pages.** GitHub Pages of the same repository needs no second secret and no other account: the deployment is authorized by the token of the run, only in the job that deploys. Vercel would have needed a token in the secrets, beside the key, and an account to keep. Pages gives up the headers Vercel set: modules are not cached as immutable and `nosniff` is not set; Blossom reads the bytes and checks their hash, so neither changes what it trusts.

**Rejected.**

- Keeping `bun run catalog sign` as a second way to publish: a signature made outside the workflow would leave the site behind the record it continues, and the workflow can be started by hand. It is removed; the steps to sign by hand in an emergency, with the same command the workflow runs, are in the roadmap.
- Committing the record after each publication: a job would need to write to the repository, and nobody reviews that commit. The site is the record, read and checked by every build.
