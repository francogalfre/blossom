# The catalog of plugins

## Goal

A user adds a plugin of this repository from the Plugins pane of settings, without building it, and nobody but the maintainer can change what is added: not whoever controls the host, its name, the repository or continuous integration.

The outline was "Publishing the index" in [plugins.md](plugins.md). This page completes it; the reasons are in [../decisions/catalog.md](../decisions/catalog.md).

## Scope

The format of the catalog, the tool that builds, signs and checks it, the configuration of the static site, the workflow that builds it, and in Blossom the port that reads it, the rules that accept it, the download and the installation of a module, the bridge and the section "Catalog" of the Plugins pane.

## Out of scope

A page of the catalog on the web. Plugins from outside this repository. Updates that install by themselves. Anything that runs on the server. Deploying, creating the project on Vercel, and making the key of production: they are the maintainer's, under "What only the maintainer does".

## The format

Three kinds of file, at the root of the site:

| Path | Holds | Cached |
|---|---|---|
| `index.json` | The index, below | 60 seconds, revalidated |
| `index.sig` | The Ed25519 signature of the exact bytes of `index.json`, 128 lowercase hexadecimal characters and nothing else | 60 seconds, revalidated |
| `modules/<identifier>/<version>.wasm` | One module | a year, immutable |
| `modules/<identifier>/<version>.js` | One script, a plugin in JavaScript | a year, immutable |

```json
{
  "catalogVersion": 2,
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
  "revoked": [
    { "sha256": "…", "identifier": "status", "version": "0.1.0", "reason": "It asked a host its README did not name." }
  ]
}
```

- What an entry says it asks for is what `plugins/index.json` says, written from the manifest by the harness, with `tokens` as the manifest declares its credentials, a `host` and a `kind` each, and `sendsWithToken`; `version` is the `version` of the package in its `Cargo.toml`, or in its `package.json` for a Bun package; `kind` is `module` for a `.wasm`, from a crate or from AssemblyScript, and `script` for a `.js`; `passed` is true only when the battery passed on those bytes in the run that built them, and the build fails otherwise, so a published entry always says true.
- There is no address of a module in the index: Blossom builds `modules/<identifier>/<version>.wasm`, or `.js` for a script, from the identifier, the version and the kind it checked, against the host it reads the index from.
- **Version 2.** Version 1 had no `kind`. Adding it changed the version, not a key an older Blossom ignores: an older Blossom refuses an index of version 2 whole, instead of listing scripts it could not run as modules. No release of Blossom read a catalog before it, so nothing breaks.
- `commit` is the commit of this repository the modules were built from. Blossom links the README of the plugin at that commit.
- The contract is `crates/protocol/src/catalog`. A key Blossom does not know is ignored; another `catalogVersion` is refused whole.

What Blossom refuses in an index it has checked the signature of, so a mistake of the build cannot reach a user: an index past 1 MiB, before its signature is checked; a `sequence` of 0; a `commit` that is not 40 lowercase hexadecimal digits; more than 256 plugins or 4 096 revocations; an identifier that is not lowercase words of letters and digits joined by hyphens, 64 at most, the rule of a file in the folder of plugins; a version that is not three whole numbers with no leading zero, 32 characters at most; a `sha256` that is not 64 lowercase hexadecimal digits; a size of 0, past 32 MiB for a module or past 4 MiB for a script; a kind other than `module` or `script`; a host, a path, a folder, a setting or a command written another way than a manifest writes it, a host it sends to that it does not ask for, a token for a host it does not ask for or twice for one host, a host it sends a token to that it does not send to with a token, more than 32 of any of them; a name, a description, a title or a reason that is not one plain line of 128 characters, by the rule of the text of a plugin; a plugin listed twice; and a module listed that the same index revokes.

## The tool

`apps/catalog`, a crate of the workspace, behind `bun run catalog`. Its README lists the commands.

- **build.** Refuses a checkout with changes, so the index names a commit that holds exactly what it built. Reads `published/index.json` and checks its signature with the key Blossom ships, reads `revoked.json`, and for each plugin of `plugins/index.json` builds it the way the plugin declares: a crate through the harness, optimized for `wasm32-unknown-unknown` with the paths of the machine written as `/blossom` and `/cargo`; a Bun package that names `blossom.module`, in AssemblyScript or JavaScript, with the `build` script of its `package.json`, which writes no path of the machine either; so the same commit and toolchain give the same bytes on another Mac or on Linux; runs the battery on those bytes and the other tests of the plugin, `cargo test` for a crate and the `test` script for a Bun package, which must leave the same bytes when it builds them again; and writes `public/`. It fails when a plugin breaks the battery or its tests, when a version published before would get other bytes, when a version is lower than the one published, when a revocation of the last publication is missing from `revoked.json`, when a module it built is revoked, and when Blossom would refuse the index it wrote.
- **sign.** Builds the catalog again on the maintainer's Mac, as `build` does, so what is signed is never an artifact of continuous integration or a folder left in `public/`. Takes a private key in PKCS#8 that is outside the repository and readable by its owner only, and whose public half Blossom trusts; refuses unless `published/` is exactly the last index signed with that key, which it keeps beside the key, as `<key>.signed`, so a record rolled back in the repository is caught. Checks the index as Blossom would and every module against it, shows what changes since the last publication, with what each new or changed plugin asks for beyond its last version, and signs only once the maintainer types the new `sequence`. Then verifies and copies the index and the signature into `published/`.
- **verify.** Checks `public/` with the key Blossom ships and refuses while it is the marker: the signature, each module by its size and its hash, no file the index does not name, `vercel.json` as it is in the repository, a `sequence` above the last published, and every revocation of the last publication kept.
- **key.** Makes a private key at a path outside the repository, with permissions for its owner only, and prints its public half.

## The site

A static project on Vercel, deployed from `apps/catalog/public` with the command line of Vercel: no function, no build on Vercel, no integration with the repository. `vercel.json` sets the type and the caching of each file, `nosniff` and no referrer. The root has no page and answers 404. A host other than Vercel serves the same folder with the same headers; nothing in Blossom depends on it but the address.

## Continuous integration

`.github/workflows/catalog.yml`, a workflow of its own beside the pipeline: on a push to `main` that changes a plugin, an SDK, the core or the catalog, and by hand, it runs `bun run catalog build` on Linux with no secret and keeps `apps/catalog/public` as an artifact for 30 days. It never signs and never deploys.

## In Blossom

Built: the core, the bridge, infrastructure and the section "Catalog" of the Plugins pane; see "The catalog" and "The Plugins pane" in [../architecture/plugins.md](../architecture/plugins.md), and the measures and words in "Built choices" of [../design/tokens.md](../design/tokens.md). The section was rendered off screen in both themes, by a script kept out of the repository, and its model has tests; it was not tried by hand, see [checks.md](checks.md).

- **The port.** The application defines a source of the catalog that reads the index and downloads a module; infrastructure implements it over `https` with the client the host already uses for `fetch`, `ureq` with `rustls`, and the checks of `crates/infrastructure/src/catalog`. Reading the catalog is a function of Blossom, never of a plugin, and shares nothing with what a plugin may reach.
- **The address.** `CATALOG_ADDRESS` in `crates/bridge/src/core.rs`, `None` as the marker until the maintainer sets the address he deploys to; `BLOSSOM_CATALOG` replaces it for development, with `https`, or plain `http` only for `127.0.0.1` and `localhost`. While the address or the key is the marker, the section says the catalog is not set up and nothing is read.
- **When it reads.** Only when the user presses "Browse the catalog" or "Refresh" in the section, and a module only when the user adds it. Nothing in the background, at start or on a timer.
- **The request.** One host, `GET` only, `https` with the usual validation of certificates, no redirect followed, no proxy, no cookie, no header but a fixed user agent with no version, and only public addresses for the name. The index is read up to 1 MiB in 15 seconds, its signature up to 128 bytes, a module up to the size of its entry in 60 seconds. A status other than 200 is a failure.
- **Accepting an index.** The signature first, against the keys compiled into Blossom, before anything of it is parsed; then the checks above; then its `sequence`, refused when it is lower than `LOWEST_SEQUENCE` of `keys.rs` or than the highest accepted, which the core keeps under `catalog.sequence` of the configuration file with the hash of that index under `catalog.digest`, and refused when it is the same with other bytes. An index accepted raises it, and its revocations are kept under `catalog.revoked`.
- **Adding.** The user picks an entry. Blossom downloads its module, refuses it unless its size and its hash are those of the entry, and hands the bytes to the host, which inspects and describes them as it does a file. The manifest it describes must be the entry: the same name, the same hosts, hosts it sends to, paths, folders, settings and contributions; a module that asks for more, or for anything else, is refused and never reaches the folder. Then it is stored under the identifier of the entry, off, with nothing granted and no setting, also when a plugin of that identifier was there.
- **Updates.** Never by themselves. An entry whose identifier is installed with another hash is offered as "Replace", with what it asks for that the installed module does not; replacing is adding, so it starts off and with nothing granted.
- **Revocations.** Every module installed, from the catalog or from a file, has its hash computed when it is described. One whose hash an accepted index revokes is turned off, cannot be turned on, and shows the reason; the user removes it. Revocations are kept in the configuration file, so they hold after a restart without reading the catalog again.
- **Failures.** One sentence each, and nothing changed: not set up, not reachable, an answer other than 200, too large, not signed by a key Blossom trusts, malformed with its detail, older than the one accepted, the sequence accepted with other bytes, and a module that is not the one the index names. A module refused by the host or by its entry is a rejection under the list, as for a file.
- **What the section shows.** For each entry: the tile, the name, the version, the description, the hosts it asks for with "Sends data to" those it sends to, the paths, the folders it asks to choose, the hidden paths it reads and its settings, written as the Plugins pane writes them; whether it passed the battery, its size, a link to its README at the commit of the index, and "Add", "Added" or "Replace". The hosts it uses a token for, which the user keeps in the Keychain, are listed with them, with those it sends to with that token; a replacement says the tokens and the sending with a token it adds.

## Threats

| Threat | What stops it | Tests |
|---|---|---|
| The host, its name in the DNS or its certificate is taken, and serves another module | The hash and the size of the entry, signed; the module is refused before the host sees it, and its hash is checked again on the thread that adds it | `an_index_changed_after_it_was_signed_is_refused`, `a_module_the_host_changed_is_refused`, `an_index_the_host_changed_is_refused`; in the tool `a_module_changed_after_signing_is_refused` |
| An older index is served again to bring back a revoked module or an older version | `sequence`, kept in the configuration file, with the hash of the index accepted, so the same `sequence` with other bytes is refused; `LOWEST_SEQUENCE`, compiled into each release, for a Blossom that never browsed; `revoked` is never dropped by the build | `an_index_with_the_sequence_accepted_and_other_bytes_is_refused`, `an_index_older_than_the_release_of_blossom_is_refused`, `an_index_older_than_the_one_accepted_is_refused_and_lists_nothing`, `a_revoked_plugin_is_turned_off_cannot_be_turned_on_and_its_revocation_is_kept`, `a_module_revoked_before_is_off_again_whenever_it_is_described_or_added_from_a_file`, `a_revoked_entry_cannot_be_added`, `the_sequence_and_the_revocations_of_the_catalog_survive_a_restart`, and through the running core with a restart `the_catalog_adds_a_plugin_off_and_refuses_what_its_signature_or_its_entry_do_not_cover`; in the tool `an_index_older_than_the_last_published_is_refused`, `a_revocation_is_never_taken_back`, `a_module_that_is_revoked_is_not_listed` |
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
| A module from the catalog replaced in the folder runs once with the grants of the plugin it replaces, between the moment it is stored and the moment the core knows, or after a restart when the configuration could not be written in between | Nothing more than for a file added by hand: the module is one the maintainer signed, and a grant never exceeds what its manifest asks for | None |

## Rotating the key

`KEYS` in `crates/infrastructure/src/catalog/keys.rs` is a list, and an index is accepted when any key of it signed it.

1. The maintainer makes a new key with `bun run catalog key`, and adds its public half to `KEYS`, after the old one, in a release of Blossom.
2. He keeps signing with the old key until most users run that release, then signs with the new one. Both are accepted meanwhile.
3. A later release drops the old key.

When the old key leaked, he skips the wait: a release with the new key only, and the catalog signed by it at once. Users of older releases stay exposed to whoever holds the leaked key until they update; nothing in a static catalog can tell an old Blossom to stop trusting it.

## Not built

- **A date of expiry.** The index would carry `expires`, a few weeks after it was signed; Blossom would refuse an index past it, and the maintainer would sign again at least that often. It closes the frozen index, and costs a publication every few weeks and a clock Blossom trusts.
- **Plugins from outside this repository**, see [../decisions/catalog.md](../decisions/catalog.md).

## What only the maintainer does

In order. Every command runs from the root of a clean checkout of `main`.

1. **Make the key.** `bun run catalog key --private ~/Documents/blossom-catalog.key`, or any path outside the repository; better on an encrypted disk image mounted only to sign, and a copy in a password manager, with the file `.signed` that sign will keep beside it. It prints the public half. Never commit the private file or put it in a secret of the repository.
2. **Paste the public key.** In `crates/infrastructure/src/catalog/keys.rs`, replace `MARKER` in `KEYS` with the 64 hexadecimal characters: `pub const KEYS: [&str; 1] = ["<public key>"];`, and keep `MARKER` for its test.
3. **Create the static project.** In Vercel, a project of type Other with no Git repository connected, or `vercel link` inside `apps/catalog/public` after a first build. The Hobby plan is enough to start.
4. **Set the floor.** At every release, `LOWEST_SEQUENCE` in `keys.rs` becomes the `sequence` of the last index published, so a new install never accepts an older one.
5. **Set the address.** In `crates/bridge/src/core.rs`, `const CATALOG_ADDRESS: Option<&str> = Some("https://<domain>/");` with the domain Vercel gives or one of the project's own. Build Blossom with both and release it. Before that, a build run with `BLOSSOM_CATALOG=https://<domain>/` reads the deployed catalog.
6. **First publication.** From a clean checkout of `main` you reviewed: `bun run catalog sign --key ~/Documents/blossom-catalog.key`, which builds everything again, runs the battery and the tests, shows what changes, and signs once you type the sequence. Compare `apps/catalog/public/index.json` with the one in the artifact `catalog-<commit>` of the workflow for the same commit: they should be the same bytes, and a difference is a reason to stop. Keep `~/Documents/blossom-catalog.signed`, which sign writes beside the key, with the key. Then `bun run catalog verify`; `cd apps/catalog/public && vercel deploy --prod`; and commit `apps/catalog/published` in a pull request.
7. **A new version of a plugin.** Its pull request raises the `version` in its `Cargo.toml`, or in its `package.json` for a plugin in AssemblyScript or JavaScript; once merged, step 6 again. A build that fails on "a published version never changes" means a plugin changed without a new version, also through a dependency or the toolchain.
8. **Revoking a module.** Add `{ "sha256", "identifier", "version", "reason" }` to `apps/catalog/revoked.json` by pull request, and give the plugin a new version or remove its folder; then step 6. Blossom turns the module off the next time the user browses the catalog.

## Cost

Vercel's Hobby plan is free for a project that is not commercial and includes 100 GB of transfer and a million requests a month, checked in December 2026; past them the project pauses until the month ends, and Pro costs 20 dollars a month for its seat. Browsing reads about 20 KB, adding a plugin about 100 to 500 KB, so the free plan covers hundreds of thousands of additions a month. The cost depends only on how many people add plugins and how large the modules are.
