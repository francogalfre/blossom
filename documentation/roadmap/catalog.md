# The catalog of plugins and adapters

## Goal

A user adds a plugin of this repository from the Plugins pane of settings, and installs or updates an adapter from the Agents pane, without building either, and nobody but the maintainer can change what is added or installed: not whoever controls the host, its name, the repository or continuous integration.

The outline was "Publishing the index" in [plugins.md](plugins.md). This page completes it; the reasons are in [../decisions/catalog.md](../decisions/catalog.md).

## Scope

The format of the catalog, the tool that builds, signs and checks it, the configuration of the static site, the workflow that builds it, and in Blossom the port that reads it, the rules that accept it, the download and the installation of a module and of a package of an adapter, the update of an adapter and its way back, the bridge, the section "Catalog" of the Plugins pane and the section "From the catalog" of the Agents pane.

## Out of scope

A page of the catalog on the web. Plugins and adapters from outside this repository. Adding an adapter from a file. Updates that install by themselves. Rewriting the hooks a tool has installed. Anything that runs on the server. Deploying, creating the project on Vercel, and making the key of production: they are the maintainer's, under "What only the maintainer does".

## The format

These files, at the root of the site:

| Path | Holds | Cached |
|---|---|---|
| `index.json` | The index, below | 60 seconds, revalidated |
| `index.sig` | The Ed25519 signature of the exact bytes of `index.json`, 128 lowercase hexadecimal characters and nothing else | 60 seconds, revalidated |
| `modules/<identifier>/<version>.wasm` | One module | a year, immutable |
| `modules/<identifier>/<version>.js` | One script, a plugin in JavaScript | a year, immutable |
| `adapters/<identifier>/<version>/manifest.json`, `main.js`, `hooks/<name>.json` | One package of an adapter, the files its manifest names | a year, immutable |

```json
{
  "catalogVersion": 3,
  "sequence": 4,
  "commit": "0123456789abcdef0123456789abcdef01234567",
  "plugins": [
    {
      "identifier": "status",
      "version": "0.2.0",
      "kind": "module",
      "displayName": "Status",
      "description": "Blossom plugin: whether GitHub, Claude and OpenAI work, from their public status pages.",
      "logo": { "catalog": "github" },
      "size": 251904,
      "sha256": "…64 lowercase hexadecimal digits…",
      "network": ["www.githubstatus.com", "status.claude.com", "status.openai.com"],
      "sends": [],
      "tokens": [],
      "sendsWithToken": [],
      "files": [],
      "folders": [],
      "settings": [],
      "hidden": [],
      "indicator": true,
      "commands": [{ "identifier": "refresh", "title": "Refresh" }],
      "panel": true,
      "passed": true
    }
  ],
  "adapters": [
    {
      "identifier": "claude",
      "version": "0.2.0",
      "kind": "adapter",
      "displayName": "Claude Code",
      "description": "Shows the sessions of Claude Code and answers its permission requests.",
      "tool": { "displayName": "Claude Code", "program": "claude" },
      "size": 112032,
      "sha256": "…the SHA-256 of manifest.json…",
      "hooks": [{ "target": ".claude/settings.json", "sha256": "…the SHA-256 of the template…" }],
      "passed": true
    }
  ],
  "revoked": [
    { "sha256": "…", "identifier": "status", "version": "0.1.0", "reason": "It asked a host its README did not name." }
  ]
}
```

- What an entry says it asks for is what `plugins/index.json` says, written from the manifest by the harness, with `tokens` as the manifest declares its credentials, a `host` and a `kind` each, and `sendsWithToken`; `version` is the `version` of the package in its `Cargo.toml`, or in its `package.json` for a Bun package; `kind` is `module` for a `.wasm`, from a crate or from AssemblyScript, and `script` for a `.js`; `passed` is true only when the battery passed on those bytes in the run that built them, and the build fails otherwise, so a published entry always says true.
- There is no address of a module in the index: Blossom builds `modules/<identifier>/<version>.wasm`, or `.js` for a script, from the identifier, the version and the kind it checked, against the host it reads the index from.
- An entry of `adapters` is what `bun run catalog build` reads from the package it built, `build/` of the adapter: its identifier, version, name and tool from the manifest, its `description` from the `package.json` of the adapter, its `size` the sum of the manifest and every file it names, its `sha256` the SHA-256 of the manifest, the digest of the package of [../architecture/adapters.md](../architecture/adapters.md), and for each template of hooks its `target`, the file of the tool relative to the home folder, and the SHA-256 of the template. `kind` is always `adapter`, and an entry of `plugins` is always `module` or `script`: an entry moved from one list to the other is refused, so neither is ever read as the other.
- **Version 3.** Version 2 had no `adapters`. A Blossom of version 2 would skip the key and confuse no adapter with a plugin, since an entry of `plugins` with the kind `adapter` is refused by it too; the version changes anyway because the meaning of `revoked` widens to packages that run outside the sandbox, and a Blossom accepts an index only when it checks all of it. No release of Blossom read a catalog yet, so nothing breaks.
- **Version 2.** Version 1 had no `kind`. Adding it changed the version, not a key an older Blossom ignores: an older Blossom refuses an index of version 2 whole, instead of listing scripts it could not run as modules. No release of Blossom read a catalog before it, so nothing breaks.
- `commit` is the commit of this repository the modules were built from. Blossom links the README of the plugin at that commit.
- The contract is `crates/protocol/src/catalog`. A key Blossom does not know is ignored; another `catalogVersion` is refused whole.

What Blossom refuses in an index it has checked the signature of, so a mistake of the build cannot reach a user: an index past 1 MiB, before its signature is checked; a `sequence` of 0; a `commit` that is not 40 lowercase hexadecimal digits; more than 256 plugins or 4 096 revocations; an identifier that is not lowercase words of letters and digits joined by hyphens, 64 at most, the rule of a file in the folder of plugins; a version that is not three whole numbers with no leading zero, 32 characters at most; a `sha256` that is not 64 lowercase hexadecimal digits; a size of 0, past 32 MiB for a module or past 4 MiB for a script; a kind other than `module` or `script`; a host, a path, a folder, a setting or a command written another way than a manifest writes it, a host it sends to that it does not ask for, a token for a host it does not ask for or twice for one host, a host it sends a token to that it does not send to with a token, more than 32 of any of them; a name, a description, a title or a reason that is not one plain line of 128 characters, by the rule of the text of a plugin; a plugin listed twice; and a module listed that the same index revokes. For `adapters`: more than 64; an identifier or a version written as above; a kind other than `adapter`; a size of 0 or past what a manifest of 64 KiB and nine files of 4 MiB hold; more than eight templates of hooks, two for the same file, a `target` that is not a path under the home folder with no `..`, no `.`, no `~` and no leading `/`, or a `sha256` that is not 64 digits; a program of the tool that is not one plain word; a name, a description or a tool that is not one plain line; an adapter listed twice, or listed while the index revokes its digest.

## The tool

`apps/catalog`, a crate of the workspace, behind `bun run catalog`. Its README lists the commands.

- **build.** Refuses a checkout with changes, so the index names a commit that holds exactly what it built. Reads `published/index.json` and checks its signature with the key Blossom ships, reads `revoked.json`, and for each plugin of `plugins/index.json` builds it the way the plugin declares: a crate through the harness, optimized for `wasm32-unknown-unknown` with the paths of the machine written as `/blossom` and `/cargo`; a Bun package that names `blossom.module`, in AssemblyScript or JavaScript, with the `build` script of its `package.json`, which writes no path of the machine either; so the same commit and toolchain give the same bytes on another Mac or on Linux; runs the battery on those bytes and the other tests of the plugin, `cargo test` one test at a time for a crate, as its `test` script does, and the `test` script for a Bun package, which must leave the same bytes when it builds them again; and writes `public/`. Then it publishes every folder of `adapters/` whose `package.json` declares `blossom.adapter`, which the mock does not: it runs the `build` script of the adapter, which is the packager of [../architecture/adapters.md](../architecture/adapters.md), reads the package from `build/` with the reader Blossom uses, runs the `test` script, builds it again and refuses it unless every file is the same bytes, and writes it under `public/adapters/<identifier>/<version>/`. It fails when a plugin breaks the battery or its tests, when an adapter does not build or its tests fail, when a package builds other bytes the second time, when a version published before would get other bytes, when a version is lower than the one published, when a revocation of the last publication is missing from `revoked.json`, when a module or a package it built is revoked, and when Blossom would refuse the index it wrote.
- **sign.** Builds the catalog again on the maintainer's Mac, as `build` does, so what is signed is never an artifact of continuous integration or a folder left in `public/`. Takes a private key in PKCS#8 that is outside the repository and readable by its owner only, and whose public half Blossom trusts; refuses unless `published/` is exactly the last index signed with that key, which it keeps beside the key, as `<key>.signed`, so a record rolled back in the repository is caught. Checks the index as Blossom would and every module against it, shows what changes since the last publication, with what each new or changed plugin asks for beyond its last version, and each new or changed adapter, that it runs as the user outside the sandbox, and the files of its tool its hooks go into, and signs only once the maintainer types the new `sequence`. Then verifies and copies the index and the signature into `published/`.
- **verify.** Checks `public/` with the key Blossom ships and refuses while it is the marker: the signature, each module by its size and its hash, each package by the hash of its manifest and every file it names by its size and its hash, no file the index does not name, `vercel.json` as it is in the repository, a `sequence` above the last published, and every revocation of the last publication kept.
- **key.** Makes a private key at a path outside the repository, with permissions for its owner only, and prints its public half.

## The site

A static project on Vercel, deployed from `apps/catalog/public` with the command line of Vercel: no function, no build on Vercel, no integration with the repository. `vercel.json` sets the type and the caching of each file, `nosniff` and no referrer. The root has no page and answers 404. A host other than Vercel serves the same folder with the same headers; nothing in Blossom depends on it but the address.

## Continuous integration

`.github/workflows/catalog.yml`, a workflow of its own beside the pipeline: on a push to `main` that changes a plugin, an adapter, an SDK, the core or the catalog, and by hand, it runs `bun run catalog build` on macOS, where the tests of the adapters run, with no secret and keeps `apps/catalog/public` as an artifact for 30 days. It never signs and never deploys. A run on `main` is never cancelled by the next push, as in the pipeline: a newer push waits for it, and only the run of a branch started by hand gives way to a newer one.

## In Blossom

Built: the core, the bridge, infrastructure and the section "Catalog" of the Plugins pane; see "The catalog" and "The Plugins pane" in [../architecture/plugins.md](../architecture/plugins.md), and the measures and words in "Built choices" of [../design/tokens.md](../design/tokens.md). The section was rendered off screen in both themes, by a script kept out of the repository, and its model has tests; it was not tried by hand, see [checks.md](checks.md).

- **The port.** The application defines a source of the catalog that reads the index and downloads a module; infrastructure implements it over `https` with the client the host already uses for `fetch`, `ureq` with `rustls`, and the checks of `crates/infrastructure/src/catalog`. Reading the catalog is a function of Blossom, never of a plugin, and shares nothing with what a plugin may reach.
- **The address.** `CATALOG_ADDRESS` in `crates/bridge/src/core.rs`, `None` as the marker until the maintainer sets the address he deploys to; `BLOSSOM_CATALOG` replaces it for development, with `https`, or plain `http` only for `127.0.0.1` and `localhost`. While the address or the key is the marker, the section says the catalog is not set up and nothing is read.
- **When it reads.** Only when the user presses "Browse the catalog" or "Refresh" in the section, and a module only when the user adds it. Nothing in the background, at start or on a timer.
- **The request.** One host, `GET` only, `https` with the usual validation of certificates, no redirect followed, no proxy, no cookie, no header but a fixed user agent with no version, and only public addresses for the name. The index is read up to 1 MiB in 15 seconds, its signature up to 128 bytes, a module up to the size of its entry in 60 seconds. A status other than 200 is a failure.
- **Accepting an index.** The signature first, against the keys compiled into Blossom, before anything of it is parsed; then the checks above; then its `sequence`, refused when it is lower than `LOWEST_SEQUENCE` of `keys.rs` or than the highest accepted, which the core keeps under `catalog.sequence` of `state.json`, next to the configuration file, with the hash of that index under `catalog.digest`, and refused when it is the same with other bytes. An index accepted raises it, and its revocations are kept under `catalog.revoked`.
- **Adding.** The user picks an entry. Blossom downloads its module, refuses it unless its size and its hash are those of the entry, and hands the bytes to the host, which inspects and describes them as it does a file. The manifest it describes must be the entry: the same name, the same hosts, hosts it sends to, paths, folders, settings and contributions; a module that asks for more, or for anything else, is refused and never reaches the folder. Then it is stored under the identifier of the entry, off, with nothing granted and no setting, also when a plugin of that identifier was there.
- **Updates.** Never by themselves. An entry whose identifier is installed with another hash is offered as "Replace", with what it asks for that the installed module does not; replacing is adding, so it starts off and with nothing granted.
- **Revocations.** Every module installed, from the catalog or from a file, has its hash computed when it is described. One whose hash an accepted index revokes is turned off, cannot be turned on, and shows the reason; the user removes it. Revocations are kept in `state.json`, next to the configuration file, so they hold after a restart without reading the catalog again.
- **Failures.** One sentence each, and nothing changed: not set up, not reachable, an answer other than 200, too large, not signed by a key Blossom trusts, malformed with its detail, older than the one accepted, the sequence accepted with other bytes, and a module that is not the one the index names. A module refused by the host or by its entry is a rejection under the list, as for a file.
- **Adapters, read.** The same reading gives the adapters of the index; nothing more is asked. The Agents pane has its own button, "Check the catalog", which reads the same index, so a user who only looks at agents is not asked to open the Plugins pane.
- **Installing an adapter.** Only when the user presses Install or Update, and only when the version of the entry is newer than the one that runs, its digest is not revoked, and no other version of it is being tried. Blossom downloads the manifest from `adapters/<identifier>/<version>/manifest.json`, an address it builds from what it checked, refuses it unless its SHA-256 is the one of the entry, reads the files it names from the same folder, each up to its size, and refuses any whose size or SHA-256 differs, and the whole when the sizes do not add up to the size of the entry. The installer, under `~/Library/Application Support/Blossom/`, refuses files that are not exactly the manifest and the files it names, at a path that is not `manifest.json`, `main.js` or `hooks/<word>.json`, or past 4 MiB, writes them into `staging/<identifier>`, a folder it creates, with files it creates and that follow no link, reads the folder back with the reader every package goes through, and refuses it unless it is its entry: the same digest, identifier, version, name, tool and hooks. Then it moves the folder that ran into `previous/<identifier>`, or makes `previous/<identifier>` empty when the version that ran is the one in the app, and renames the new one to `adapters/<identifier>`.
- **Trusting it.** The core adds the digest of the entry to `catalog.installed` of `state.json`, next to the configuration, when it hands the files to the installer, and a package of `adapters/` runs only when its digest is there; the 64 last are kept.
- **Trying it.** Every adapter that runs the package starts again on it, and installing a package Blossom did not have adds an adapter for it to the Agents pane, on. A trial waits while every adapter of the package is off. When one introduces itself the trial is over and `previous/<identifier>` is deleted; when one stops before, the folder kept comes back, or the one from the catalog is removed when the app had brought the version before, the adapter starts again on that version, and the pane says which version did not start and why. Until then the pane says which version is being started and that the one before is kept. A version before that an index revoked meanwhile is deleted rather than brought back. A quit in between leaves the trial for the next start, where the installer reports it before any adapter is launched; an installation cut before its rename leaves `staging/`, which the next start deletes, and one cut between the two renames is undone at the next start.
- **Hooks.** When the version that now runs has templates of hooks other than the one before, its row says that the hooks connected before are out of date and that connecting the tool again repairs them; Blossom writes nothing into the files of a tool.
- **A revoked adapter.** When an accepted index revokes the digest of the package an adapter runs, included or from the catalog, the adapter stops with the reason "revoked", does not start again while that package is the one that resolves, and its row in "From the catalog" says "Withdrawn" with the reason.
- **What "From the catalog" shows.** For an adapter Blossom has, only when there is something to say: a newer version, with "Update", the version it replaces, whether its hooks differ, that it runs as the user outside the sandbox, the files of the tool its hooks go into, its size, whether its tests passed and its README; or "Starting <version>…" during a trial; or "Withdrawn"; or that its hooks changed. Then the adapters of others the catalog lists that Blossom does not have, each with "Install" and the same facts. "Installing…" while one is installed, and one installation at a time.
- **What the section shows.** For each entry: the tile, the name, the version, the description, the hosts it asks for with "Sends data to" those it sends to, the paths, the folders it asks to choose, the hidden paths it reads and its settings, written as the Plugins pane writes them; whether it passed the battery, its size, a link to its README at the commit of the index, and "Add", "Added" or "Replace". The hosts it uses a token for, which the user keeps in the Keychain, are listed with them, with those it sends to with that token; a replacement says the tokens and the sending with a token it adds.

## Threats

| Threat | What stops it | Tests |
|---|---|---|
| The host, its name in the DNS or its certificate is taken, and serves another module | The hash and the size of the entry, signed; the module is refused before the host sees it, and its hash is checked again on the thread that adds it | `an_index_changed_after_it_was_signed_is_refused`, `a_module_the_host_changed_is_refused`, `an_index_the_host_changed_is_refused`; in the tool `a_module_changed_after_signing_is_refused` |
| An older index is served again to bring back a revoked module or an older version | `sequence`, kept in `state.json` next to the configuration file, with the hash of the index accepted, so the same `sequence` with other bytes is refused; `LOWEST_SEQUENCE`, compiled into each release, for a Blossom that never browsed; `revoked` is never dropped by the build | `an_index_with_the_sequence_accepted_and_other_bytes_is_refused`, `an_index_older_than_the_release_of_blossom_is_refused`, `an_index_older_than_the_one_accepted_is_refused_and_lists_nothing`, `a_revoked_plugin_is_turned_off_cannot_be_turned_on_and_its_revocation_is_kept`, `a_module_revoked_before_is_off_again_whenever_it_is_described_or_added_from_a_file`, `a_revoked_entry_cannot_be_added`, `the_sequence_and_the_revocations_of_the_catalog_survive_a_restart`, and through the running core with a restart `the_catalog_adds_a_plugin_off_and_refuses_what_its_signature_or_its_entry_do_not_cover`; in the tool `an_index_older_than_the_last_published_is_refused`, `a_revocation_is_never_taken_back`, `a_module_that_is_revoked_is_not_listed` |
| The public key is replaced | It is compiled into Blossom, not read from anywhere; only an index signed by it is parsed | `a_key_an_index_does_not_come_from_reads_nothing_of_it`, `a_signature_of_other_bytes_or_by_another_key_is_refused`; in the tool `an_index_signed_by_another_key_is_refused` |
| A module that is not what its entry says | The host describes it and Blossom compares the manifest with the entry before storing it | `a_module_is_admitted_only_when_it_is_what_its_entry_says`; the probe, which asks for a host its entry leaves out, refused and never stored, in `the_catalog_adds_a_plugin_off_and_refuses_what_its_signature_or_its_entry_do_not_cover` |
| An index that is huge, nested deep, cut, of another version or not JSON | 1 MiB before the signature; the signature before parsing; every limit after | `an_index_past_one_mebibyte_is_refused_before_its_signature_is_checked`, `a_signed_index_that_is_not_one_is_malformed`, `an_index_with_more_entries_than_fit_is_refused`, `an_entry_must_carry_a_digest_and_a_size_a_module_can_have`, `what_an_entry_asks_for_is_written_the_way_a_manifest_writes_it`, `an_index_or_a_signature_past_its_limit_is_refused`, `a_catalog_that_does_not_answer_in_time_is_unreachable` |
| A name with characters that would end up in a path or an address | An identifier and a version are checked before a path or an address is built from them | `a_name_that_would_end_up_in_a_path_or_an_address_is_refused`, `a_version_that_is_not_three_whole_numbers_is_refused`, `an_entry_blossom_would_refuse_fails_the_build` |
| A version published once gets other bytes | The build compares with the last publication | `a_published_version_that_would_build_other_bytes_fails_the_build`, `a_version_that_goes_back_fails_the_build`, `the_same_version_with_the_same_bytes_is_published_again` |
| A redirect to another host, an address that is not `https`, a request that says who the user is | No redirect is followed; the address is checked once; a request carries only the host and a fixed user agent | `a_redirect_is_never_followed`, `an_address_that_could_reach_elsewhere_or_carry_something_is_refused`, `a_request_carries_nothing_but_the_host_and_a_fixed_user_agent`, `without_an_address_or_with_the_marker_for_a_key_nothing_is_read` |
| The private key leaks through the repository or a runner | It is made outside the repository for its owner only, refused when it is not, and never read by continuous integration | `a_private_key_is_made_only_outside_the_repository_and_for_its_owner`, `a_key_others_can_read_or_kept_in_the_repository_signs_nothing` |
| Something signs without a person | Signing waits for the sequence typed by hand; continuous integration has no key | `nothing_is_signed_unless_the_maintainer_types_the_sequence` |
| Continuous integration, or anything that writes `public/`, swaps a module and its hash while keeping the entry, so the summary reads as the honest one | `sign` builds the catalog again from the clean checkout before it signs; the artifact of continuous integration is only compared, never signed | The command in `apps/catalog/src/main.rs`; found by the review below |
| The record `apps/catalog/published` and `revoked.json` are rolled back in the repository, to sign away a revocation under the next sequence | `sign` compares the record with the last index signed with the key, kept beside it | `a_record_rolled_back_in_the_repository_signs_nothing` |
| A key of small order slips into `KEYS`, which would accept a forged signature | Such a key is no key | `a_key_of_small_order_trusts_nothing_and_a_forgery_with_it_is_refused`, `every_key_blossom_ships_is_the_marker_or_a_key_it_can_trust` |
| A commit merged in `main` runs while the maintainer builds and signs, with his rights, and reads the key or signs other bytes | Nothing in the code: the tool, its dependencies, and the tests and builds of the plugins run as him | None. The maintainer merges only what he reviewed, keeps the key on a volume he mounts only to sign, and signs from a checkout he reviewed since the last publication; a signer kept apart from the repository, or a hardware key, would close it, and is not built |
| Blossom ships without a key | The marker is no key: nothing is read, and publishing is refused | `without_a_key_nothing_is_trusted_and_the_marker_is_no_key`, `without_an_address_or_with_the_marker_for_a_key_nothing_is_read`, `publishing_is_refused_while_blossom_ships_the_marker` |
| The last index accepted is served forever, hiding newer revocations | Nothing yet | None: a date of expiry, below, would close it |
| The host serves another package of an adapter, more hooks or another tool, or one file changed | The SHA-256 of the manifest is signed in the entry, and the manifest names the size and SHA-256 of every file; the installer reads the folder back and refuses it unless the package is its entry | `a_package_the_host_changed_is_refused`, `a_package_is_fetched_file_by_file_from_its_own_address`, `a_package_that_is_not_its_entry_is_refused_and_leaves_nothing_behind`, `a_package_is_what_its_entry_says_or_it_is_refused`; in the tool `a_manifest_changed_after_signing_is_refused`, `an_adapter_is_published_under_its_own_path_and_verified_file_by_file` |
| An older index is served again to install a revoked adapter or an older, vulnerable version | `sequence` and `LOWEST_SEQUENCE` as for plugins; Blossom installs only a version newer than the one that runs and offers no way back; a revoked digest is never installed and stops what runs it | `an_adapter_is_installed_only_when_it_is_newer_than_the_one_that_runs_and_not_revoked`, `a_version_that_is_not_newer_than_the_one_that_runs_is_never_installed`, `a_revoked_adapter_stops_whether_it_came_with_blossom_or_from_the_catalog`, `an_index_that_lists_an_adapter_it_revokes_or_one_twice_is_refused`; in the tool `an_adapter_keeps_the_rules_of_a_version_as_a_plugin_does`, `a_revoked_package_or_one_blossom_would_refuse_fails_the_build` |
| A package written by hand in the folder of the catalog, with its version raised, or its manifest changed after the installation, so it stands in for the included one | A package of the catalog runs only when its digest is one Blossom fetched from a signed entry to install, kept under `catalog.installed` of `state.json`; otherwise the included one runs | `a_package_of_the_catalog_runs_only_when_blossom_installed_it_from_the_index`, `a_package_of_the_catalog_blossom_did_not_install_from_the_index_never_runs`, `the_digest_of_a_package_is_trusted_once_its_signed_entry_is_fetched_to_be_installed`, and the revocation by digest at launch in `a_package_runs_its_entry_with_the_runtime_and_the_arguments_of_the_configuration` |
| An entry of an adapter presented as a plugin, or the reverse; a package served as a module or a module as a package | The kind is checked in each list, and the address is built from the list, `modules/` or `adapters/`; a hash names the bytes whatever they are | `an_adapter_listed_as_a_plugin_or_a_plugin_listed_as_an_adapter_is_refused`, `a_package_is_never_read_as_a_module_nor_a_module_as_a_package` |
| A name of an adapter, a version or a target of hooks that would end up in a path | Checked before an address or a folder is built from them, by the index, by the reader of a manifest and by the installer | `an_adapter_whose_name_or_hooks_would_end_up_in_a_path_is_refused`, `a_target_is_a_path_under_the_home_folder_that_cannot_leave_it`, `a_template_of_hooks_is_one_lowercase_word_in_the_folder_of_hooks`, `a_hostile_identifier_names_no_folder`, `an_adapter_is_a_package_or_a_command_and_never_both` |
| A package that writes outside its folder: `..`, an absolute path, a link planted where it is written, a file past its limit | Only `manifest.json`, `main.js` and `hooks/<word>.json` are written, into a folder the installer creates, with files created new and following no link, each within its limit; a file read follows no link either | `a_package_never_writes_outside_its_folder`, `a_package_whose_files_are_not_its_manifest_resolves_to_nothing` |
| An installation cut half way | Nothing is read until the last rename; the next start deletes `staging/` and undoes a swap left half done | `an_interrupted_installation_is_never_read_and_is_undone_at_the_next_start`, `an_update_left_untried_by_a_quit_is_tried_again_at_the_next_start` |
| An update that does not start | The version before is kept until the new one introduces itself, and comes back when it stops first | `an_update_installed_beside_the_previous_restarts_the_adapter_on_the_new_version`, `a_new_version_that_presents_itself_is_kept_and_its_other_hooks_are_flagged`, `a_new_version_that_does_not_start_is_rolled_back_and_says_why`, `what_the_previous_launch_says_does_not_decide_the_trial`, `an_update_is_installed_whole_beside_the_included_one_and_tried_before_it_is_kept`, `an_update_that_does_not_start_goes_back_to_the_version_before`, and a version before that was revoked meanwhile is deleted instead of brought back: `a_revoked_version_before_is_never_brought_back` |
| A package checked at launch is replaced on disk before the runtime reads it, by a restore that runs at the same moment | The launch reads the folder by its path, and the installer does one thing at a time; a restore never brings back a revoked version | None beyond that: the window is milliseconds, needs a trial that failed and a second launch of the same package, and can only run the version the installer restored. Folders by version with a pointer would close it, and are not built |
| A signed adapter that is malicious | Nothing in the code: it runs as the user until it is revoked and the user checks the catalog | None. The review of "Contributing an adapter" in [../contributing.md](../contributing.md) is the barrier, and it reads more than for a plugin |
| An update that starts and misbehaves later | Nothing: going back is only for a version that does not introduce itself | None. The user turns the adapter off; the maintainer revokes the version and publishes a newer one |
| A module from the catalog replaced in the folder runs once with the grants of the plugin it replaces, between the moment it is stored and the moment the core knows, or after a restart when the configuration could not be written in between | Nothing more than for a file added by hand: the module is one the maintainer signed, and a grant never exceeds what its manifest asks for | None |

## Rotating the key

`KEYS` in `crates/infrastructure/src/catalog/keys.rs` is a list, and an index is accepted when any key of it signed it.

1. The maintainer makes a new key with `bun run catalog key`, and adds its public half to `KEYS`, after the old one, in a release of Blossom.
2. He keeps signing with the old key until most users run that release, then signs with the new one. Both are accepted meanwhile.
3. A later release drops the old key.

When the old key leaked, he skips the wait: a release with the new key only, and the catalog signed by it at once. Users of older releases stay exposed to whoever holds the leaked key until they update; nothing in a static catalog can tell an old Blossom to stop trusting it.

## Not built

- **A date of expiry.** The index would carry `expires`, a few weeks after it was signed; Blossom would refuse an index past it, and the maintainer would sign again at least that often. It closes the frozen index, and costs a publication every few weeks and a clock Blossom trusts.
- **Plugins and adapters from outside this repository**, see [../decisions/catalog.md](../decisions/catalog.md).
- **Going back by hand.** An adapter goes back to the version before only when the new one does not start. A way for the user to ask for an older version is not built, on purpose: a revocation and a newer version are how a bad version is replaced.
- **The packager.** `bun run catalog build` runs the `build` script of each adapter and reads `build/`; the packager and the reader of a package are those of [../architecture/adapters.md](../architecture/adapters.md). Every adapter of the repository declares `blossom.adapter` and builds with `blossom-adapter`, so the catalog publishes each, and the app brings them under `Contents/Resources/adapters`.

## What only the maintainer does

In order. Every command runs from the root of a clean checkout of `main`.

1. **Make the key.** `bun run catalog key --private ~/Documents/blossom-catalog.key`, or any path outside the repository; better on an encrypted disk image mounted only to sign, and a copy in a password manager, with the file `.signed` that sign will keep beside it. It prints the public half. Never commit the private file or put it in a secret of the repository.
2. **Paste the public key.** In `crates/infrastructure/src/catalog/keys.rs`, replace `MARKER` in `KEYS` with the 64 hexadecimal characters: `pub const KEYS: [&str; 1] = ["<public key>"];`, and keep `MARKER` for its test.
3. **Create the static project.** In Vercel, a project of type Other with no Git repository connected, or `vercel link` inside `apps/catalog/public` after a first build. The Hobby plan is enough to start.
4. **Set the floor.** At every release, `LOWEST_SEQUENCE` in `keys.rs` becomes the `sequence` of the last index published, so a new install never accepts an older one.
5. **Set the address.** In `crates/bridge/src/core.rs`, `const CATALOG_ADDRESS: Option<&str> = Some("https://<domain>/");` with the domain Vercel gives or one of the project's own. Build Blossom with both and release it. Before that, a build run with `BLOSSOM_CATALOG=https://<domain>/` reads the deployed catalog.
6. **First publication.** From a clean checkout of `main` you reviewed: `bun run catalog sign --key ~/Documents/blossom-catalog.key`, which builds everything again, runs the battery and the tests, shows what changes, and signs once you type the sequence. Compare `apps/catalog/public/index.json` with the one in the artifact `catalog-<commit>` of the workflow for the same commit: they should be the same bytes, and a difference is a reason to stop. Keep `~/Documents/blossom-catalog.signed`, which sign writes beside the key, with the key. Then `bun run catalog verify`; `cd apps/catalog/public && vercel deploy --prod`; and commit `apps/catalog/published` in a pull request.
7. **A new version of an adapter, or a new adapter.** Its pull request raises the `version` in the `package.json` of the adapter and passes the review of "Contributing an adapter" in [../contributing.md](../contributing.md); a new one declares `blossom.adapter` and a `description`. Once merged, step 6 again: the summary shows each adapter added or changed, that it runs outside the sandbox, and the files of the tool its hooks go into; read it before typing the sequence. Blossom offers it as Update or Install the next time a user checks the catalog, never by itself. A release of Blossom that brings a newer version of an adapter inside the app needs nothing from the catalog: the newer version wins.
8. **A new version of a plugin.** Its pull request raises the `version` in its `Cargo.toml`, or in its `package.json` for a plugin in AssemblyScript or JavaScript; once merged, step 6 again. A build that fails on "a published version never changes" means a plugin changed without a new version, also through a dependency or the toolchain.
9. **Revoking a module or a package.** Add `{ "sha256", "identifier", "version", "reason" }` to `apps/catalog/revoked.json` by pull request, with the `sha256` of the module, or for an adapter the `sha256` of its entry, the digest of its manifest, and give it a new version or remove its folder; then step 6. Blossom turns the module off, or stops the adapter, the next time the user checks the catalog. An adapter that ships inside a release is revoked the same way, by the digest of its package as built for that release; ship a release with a newer version as well.

## Cost

Vercel's Hobby plan is free for a project that is not commercial and includes 100 GB of transfer and a million requests a month, checked in December 2026; past them the project pauses until the month ends, and Pro costs 20 dollars a month for its seat. Browsing reads about 20 KB, adding a plugin about 100 to 500 KB, so the free plan covers hundreds of thousands of additions a month. The cost depends only on how many people add plugins and how large the modules are.
