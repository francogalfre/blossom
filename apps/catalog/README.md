# Catalog

The catalog of plugins and adapters that Blossom downloads, and the tool that builds and checks it. It is published to GitHub Pages of this repository by `.github/workflows/catalog.yml` whenever a change to it is merged into `main`. Why it works this way is in [the decision](../../documentation/decisions/catalog.md), and the whole specification, with the workflow, the threats and their tests, in [the roadmap](../../documentation/roadmap/catalog.md).

| Here | What it is |
|---|---|
| `src/` | The tool behind `bun run catalog` |
| `revoked.json` | The modules withdrawn, edited by pull request; a revocation is never taken back |
| `public/` | What `bun run catalog build` writes and the workflow signs and deploys; never committed |

## Commands

| Command | Who runs it | What it does |
|---|---|---|
| `bun run catalog build` | The workflow of the catalog | From a clean checkout, continues the catalog published at the site, checked with the keys Blossom ships. Every plugin of `plugins/index.json` and every adapter of `adapters/` that declares `blossom.adapter`, the mock never, whose version is published is kept: its entry is copied from the index and its files are downloaded from the site and checked against it. Only a new plugin or version is built, a crate with cargo and a Bun package with the `build` script of its `package.json`, with its tests, `cargo test` or its `test` script, and the battery on the bytes it publishes; only a new adapter or version is packed with its `build` script, tested with its `test` script and built again to check the bytes. Writes `public/` with `index.json`, `modules/`, where a plugin in JavaScript is a `.js`, and `adapters/<identifier>/<version>/`, unsigned, with what changes since then; or writes nothing when nothing changed. Fails if the folder of a published version changed without a new version, a file kept is not the one the index names, a version goes back, a revocation is dropped, or a plugin or an adapter fails. |
| `bun run catalog check` | The job `catalog` of CI, on every pull request that can change the catalog, and anyone, with no step before | The rules of versions and revocations of `build` against the catalog published, with the new plugins and adapters built once, without the tests, and without downloading or writing anything. Fails, and says that nothing was checked, when it cannot read the site. |
| `bun run catalog verify` | The workflow, before deploying | Checks `public/` with the key Blossom ships: the signature, every module, every file of every package, no file the index does not name, and a sequence above the one published at the site. Refuses while Blossom ships the marker. |
| `bun run catalog key --private <path>` | The maintainer, once per key | Makes a private key at a path outside the repository, readable by him only, and prints its public half. |

`build`, `check` and `verify` read `index.json` and `index.sig` from `https://galfrevn.github.io/blossom/`, or from the address in `BLOSSOM_CATALOG`, which the workflows set to the Pages of their repository, with no redirect. When both answer 404 nothing is published yet and the catalog starts at sequence 1; when the site cannot be read they fail. A change to the folder of a published plugin or adapter, its `README.md` aside, needs a new version; a change to an SDK, the core or a dependency does not, since a published version is never built again.

The tool does not sign: the job `sign` of the workflow does, with `openssl` and a secret. Loading that secret, the first publication and what to do when the key leaks are in "What only the maintainer does" of [the roadmap](../../documentation/roadmap/catalog.md#what-only-the-maintainer-does).
