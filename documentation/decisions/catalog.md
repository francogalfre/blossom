# The catalog is static files signed by the maintainer, away from any automatic run

**Status:** accepted

## Context

Until now a user added a plugin by building it and picking its `.wasm` file. A catalog lets a user add a plugin of this repository from the Plugins pane of settings, which means Blossom runs code it downloaded. That is the point where a project of this kind is compromised: the sandbox and the permissions, off until the user grants them, bound what a bad plugin does once it runs, but whoever controls the host of the catalog, its name in the DNS, the repository or the account that publishes must not be able to change what users add. "Publishing the index" in [../roadmap/plugins.md](../roadmap/plugins.md) specified the outline; [../roadmap/catalog.md](../roadmap/catalog.md) completes it, with the format, the commands, what Blossom checks, the threats with their tests and the steps only the maintainer can take. Each choice below is the most conservative option. They are provisional, for the maintainer to confirm, and listed in [Provisional decisions](../roadmap/README.md#provisional-decisions).

## Decision

**What is trusted.** A module is trusted only through an index that names its hash, and an index only through an Ed25519 signature of its exact bytes by a key whose public half is compiled into Blossom. Nothing else is trusted: not the host that serves the files, not `https`, not the DNS, not the repository, not continuous integration.

**Where plugins come from.** A plugin enters the catalog only through a pull request that adds its folder under `plugins/` of this repository: its source, its README with every section, the battery of rules every plugin passes and a review by the maintainer, as "Contributing a plugin" in [../plugins.md](../plugins.md) says. There are no submissions by any other way, no accounts and no upload of a binary: the module published is always built from the code merged in `main`.

**What is published.** Static files, and nothing that runs on a server:

- `index.json`, the index: the version of its format, a `sequence` that grows with every publication, the commit it was built from, one entry per plugin, and `revoked`, every module withdrawn.
- `index.sig`, 128 lowercase hexadecimal characters: the Ed25519 signature of the bytes of `index.json`. The roadmap named it `index.json.sig`; one dot keeps the copy of the record in the repository within the rule of names.
- `modules/<identifier>/<version>.wasm`, one module per plugin and version, or `modules/<identifier>/<version>.js` for a plugin in JavaScript, which the `kind` of its entry says. A version once published never changes.

**Where it is served.** A static project on Vercel with no function, no build on Vercel and no database: the folder the maintainer signed is uploaded with the command line of Vercel. Modules are cached for a year as immutable, the index and its signature for one minute. The root of the site answers 404: there is no page to browse; plugins are browsed and added only in settings. No API and no separate storage of objects are needed: the whole catalog is a few megabytes that change only when the maintainer publishes, every file is either signed or named by a signed hash, and a static host can be replaced by any other without changing what Blossom trusts.

**Built in the open, signed by hand.** `bun run catalog build` builds every plugin listed in `plugins/index.json` from a clean checkout, optimized for `wasm32-unknown-unknown` with the paths of the machine taken out, or with the `build` script of a plugin in AssemblyScript or JavaScript, runs its tests and the battery on the exact bytes it publishes, computes the size and the SHA-256 of each module and writes the folder with no signature. A workflow runs it with no secret and keeps the folder as an artifact; it never signs and never deploys. `bun run catalog sign` runs on the maintainer's Mac, with a private key that lives outside the repository and outside continuous integration: it builds the catalog again from the clean checkout, so the artifact of continuous integration is never what gets signed, checks the record of the repository against the last index signed with that key, shows what changes since the last publication, waits for the maintainer to type the new `sequence`, signs, and checks the signature with the key Blossom ships. `bun run catalog verify` checks the folder again before it is uploaded and refuses while Blossom ships the marker in place of a key.

**The record.** The signed index and its signature of each publication are committed under `apps/catalog/published`, so the history of what was published is public, the next build continues its `sequence` and refuses to give a published version other bytes, and a revocation is never dropped. The modules are not committed: they are built again from the commit the index names.

**What Blossom does.** It reads the index only when the user opens the catalog in the Plugins pane or presses Refresh, from the one host compiled into it, over `https` with the usual validation, with no redirect, no cookie, no identifier and a fixed user agent; checks the signature, refuses an index whose `sequence` is lower than the highest it accepted and keeps that number in the configuration file; downloads a module only when the user adds it, refuses it unless its size and its hash are those of the index, puts it through the same inspection and description as a file, refuses it unless its manifest is the one the index described, and installs it off with nothing granted. Nothing happens in the background. An installed module whose hash an accepted index revokes is turned off, cannot be turned on, and says why.

**The keys.** The public key is a constant in `crates/infrastructure/src/catalog/keys.rs`, a list so that two keys are accepted while one replaces the other. Until the maintainer fills it, it holds a marker, Blossom says the catalog is not set up and reads nothing, and the check before publishing fails.

## Consequences

- The host, the DNS, the repository and continuous integration can make the catalog unavailable, or serve the last index the user already accepted again, but cannot make Blossom install a module the maintainer did not sign, nor an index older than one it accepted or than the release it runs, nor turn a revoked module back on. A Blossom that never accepted the index that revokes a module can still be served an older signed index that lists it, back to the sequence its release names in `LOWEST_SEQUENCE`; raising that number at every release bounds it.
- Building and signing run the code of the repository, its dependencies and the tests of its plugins with the maintainer's rights, so a commit merged in `main` could read the key. The review of every merge is what stands between them; a signer kept apart from the repository, or a hardware key, would close it and is not built.
- A stolen private key can sign anything until a release of Blossom stops accepting it. The key is the maintainer's alone, kept off the repository and off every runner, and rotated as [../roadmap/catalog.md](../roadmap/catalog.md) describes.
- An index served again and again, the same the user already has, hides what was published after it. Blossom cannot tell without a date in the index and a clock it trusts; a date of expiry is specified and not built.
- A rebuild that gives a published version other bytes, after a change of the toolchain or of a dependency, fails the build: the plugin takes a new version.
- Updating a plugin from the catalog replaces it like adding a file over it, off and with nothing granted, after the user saw what the new version asks for beyond the old.
- The catalog is browsed only in settings. Vercel shows nothing at the root.
- Rejected: a server with an API, a database or storage of objects, which would add something to run, to secure and to pay for, and trust nothing more.
- Rejected: signing in continuous integration with a key in its secrets, which would let anyone who controls the repository or a runner publish.
- Rejected: `https` alone as the guarantee, which trusts whoever controls the host or its certificate.
- Rejected: deploying from the repository through the integration of Vercel with GitHub, which would let a merge publish files; the deployment is the maintainer's, from the folder he checked.
- Rejected: an address for each module in the index; Blossom builds it from the identifier and the version it checked, so the index cannot point anywhere else.

## Adapters

An adapter is a package, the format of [../architecture/adapters.md](../architecture/adapters.md): a manifest, one bundled file of JavaScript and the templates of its hooks. Blossom brings the adapters of this repository inside the app; the catalog serves their updates and the adapters of others, in the same format. An adapter is not sandboxed: it is a process with the rights of the user, which reads what the user can read and reaches the network, and its hooks run inside the tools of the user. Installing one from the network is running code nobody on the Mac reviewed, and the signature of the index is the only thing between the host and that code. So everything that holds for a plugin holds for an adapter, with no exception, and a few things more.

**Where adapters come from.** A pull request that adds or changes a folder under `adapters/` of this repository, reviewed by the maintainer with the list of "Contributing an adapter" in [../contributing.md](../contributing.md), more demanding than the one for a plugin. The catalog publishes only what `bun run catalog build` packs from `main`, with the packager of the repository; the mock is never published. Blossom installs an adapter only from the catalog: there is no adding one from a file. A user who wants to run a program of their own writes its command in settings, which downloads nothing.

**What is published.** The index, at version 3, gains `adapters`, beside `plugins`: for each adapter its identifier, its version, the kind `adapter`, its name, its description, the tool it serves, its size, the SHA-256 of its manifest, which is the digest of the package, and for each template of hooks the file of the tool it goes into and its SHA-256, so the summary of the maintainer, the review and the pane see what an adapter touches. The files of a package are published under `adapters/<identifier>/<version>/`, its manifest, its `main.js` and `hooks/<name>.json`, and never change.

**What Blossom does.** It reads the adapters of the index with the index, under the same signature, `sequence` and revocations. It downloads a package only when the user presses Install or Update, from the address it builds from the identifier and the version it checked: the manifest first, refused unless its SHA-256 is the one of the entry, then each file the manifest names, refused unless it has the size and the SHA-256 the manifest gives, and the whole unless it adds up to the size of the entry. It writes the files into a new folder, reads the folder back with the reader every package goes through, refuses it unless the package is its entry, the same identifier, version, name, tool and hooks, and only then renames it into place. It never installs a version that is not newer than the one that runs, included or from the catalog, and offers no way to ask for an older one: going back is what happens by itself when a new version does not start.

**Updating.** Nothing updates by itself. The pane says that a newer version is in the catalog, which hooks it brings and whether they differ from those of the version that runs, and the user presses Update. The new version is installed beside the one that runs, which is kept, in `previous/`, and every adapter that runs that package starts again on the new one. Once it introduces itself, the version kept is deleted; when it stops before, the version kept comes back, the adapter starts again on it and the pane says which version did not start and why. A quit or a crash in between leaves both, and the next start tries the new version again; an installation cut before the rename leaves nothing that is read and is cleaned at the next start.

**Hooks.** Blossom never rewrites the hooks installed in the files of a tool. When the version that now runs brings other templates than the one before, the pane says that the hooks connected before are out of date, and reconnecting is what repairs them.

**Revocation.** A package whose digest an accepted index revokes, included in the app or from the catalog, stops at once, does not start again, and its row says why. The revocation is kept in the configuration file, so it holds after a restart without reading the catalog again.

### Consequences

- What reaches a user is what the maintainer signed and nothing else: the host, its name, the repository and continuous integration can withhold an update or serve the last index again, but cannot make Blossom run a package the maintainer did not sign, nor an older version than the one that runs, nor bring a revoked one back.
- A package that was signed and is malicious runs with the rights of the user until it is revoked and the user browses the catalog. The review is the barrier before the signature, and the reason it reads more than for a plugin.
- An update that starts but misbehaves afterwards is kept: going back is only for a version that does not introduce itself. The user can turn it off; an older version is not offered.
- Rejected: adding a package from a file, which would let anything the user is talked into run outside the sandbox with no review.
- Rejected: updating by itself, also for an included adapter.
- Rejected: installing an older version on request, which would let a user be talked into a version that was replaced for a reason; a revocation, not a downgrade, withdraws a bad version.
- Rejected: replacing the version that runs before the new one starts, which leaves nothing to go back to.
- Rejected: rewriting the hooks of a tool on update, which edits files of the user's tools without them asking.

## If the catalog ever accepts plugins built outside this repository

Not built, and not planned. It would need: a place to receive binaries and their source, which is storage of objects and accounts; a build by the project from the submitted source, reproducible so a reviewer can rebuild it, before anything is listed; a name space per author, so one author cannot take the identifier of another; the source repository and the commit of each entry in the index; a review of each version by the project; and probably a signature by the author under the maintainer's, so a compromise of either alone publishes nothing.
