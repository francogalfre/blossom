# Catalog

The catalog of plugins and adapters that Blossom downloads, and the tool that builds and checks it. It is published to GitHub Pages of this repository by `.github/workflows/catalog.yml` whenever a change to it is merged into `main`. Why it works this way is in [the decision](../../documentation/decisions/catalog.md), and the whole specification, with the workflow, the threats and their tests, in [the roadmap](../../documentation/roadmap/catalog.md).

| Here | What it is |
|---|---|
| `src/` | The tool behind `bun run catalog` |
| `revoked.json` | The modules withdrawn, edited by pull request; a revocation is never taken back |
| `published/` | The index and the signature published, which the workflow fetches from the site before it builds; never committed |
| `public/` | What `bun run catalog build` writes and the workflow signs and deploys; never committed |

## Commands

| Command | Who runs it | What it does |
|---|---|---|
| `bun run catalog build` | The workflow of the catalog | From a clean checkout, builds every plugin of `plugins/index.json`, a crate with cargo and a Bun package with the `build` script of its `package.json`, runs its tests, `cargo test` or its `test` script, and the battery on the bytes it publishes, then packs every adapter of `adapters/` that declares `blossom.adapter`, the mock never, with its `build` script, runs its `test` script and builds it again to check the bytes. Continues the catalog in `published/`, checked with the keys Blossom ships, and writes `public/` with `index.json`, `modules/`, where a plugin in JavaScript is a `.js`, and `adapters/<identifier>/<version>/`, unsigned, with what changes since then; or writes nothing when nothing changed. Fails if a published version would change, a version goes back, a revocation is dropped, or a plugin or an adapter fails. |
| `bun run catalog check` | The job `catalog` of CI, on every pull request that can change the catalog | The rules of versions and revocations of `build` against `published/`, on what it builds once, without the tests and without writing anything. |
| `bun run catalog verify` | The workflow, before deploying | Checks `public/` with the key Blossom ships: the signature, every module, every file of every package, no file the index does not name, and a sequence above the one published. Refuses while Blossom ships the marker. |
| `bun run catalog key --private <path>` | The maintainer, once per key | Makes a private key at a path outside the repository, readable by him only, and prints its public half. |

Without `published/`, `build` and `check` start the catalog from nothing. To see what the workflow would build, fetch what is published first: `curl -sSf --create-dirs -o apps/catalog/published/index.json https://galfrevn.github.io/blossom/index.json` and the same for `index.sig`.

The tool does not sign: the job `sign` of the workflow does, with `openssl` and a secret. Loading that secret, the first publication and what to do when the key leaks are in "What only the maintainer does" of [the roadmap](../../documentation/roadmap/catalog.md#what-only-the-maintainer-does).
