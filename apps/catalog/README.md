# Catalog

The catalog of plugins and adapters that Blossom downloads: the tool that builds, signs and checks it, and the configuration of the static site that serves it. Why it works this way is in [the decision](../../documentation/decisions/catalog.md), and the whole specification, with the threats and their tests, in [the roadmap](../../documentation/roadmap/catalog.md).

| Here | What it is |
|---|---|
| `src/` | The tool behind `bun run catalog` |
| `vercel.json` | The configuration of the static site: headers and caching, no function |
| `revoked.json` | The modules withdrawn, edited by pull request; a revocation is never taken back |
| `published/` | The signed index and its signature of the last publication, committed after each one |
| `public/` | What `bun run catalog build` writes and the maintainer signs and deploys; never committed |

## Commands

| Command | Who runs it | What it does |
|---|---|---|
| `bun run catalog build` | Continuous integration, or the maintainer | From a clean checkout, builds every plugin of `plugins/index.json`, a crate with cargo and a Bun package with the `build` script of its `package.json`, runs its tests, `cargo test` or its `test` script, and the battery on the bytes it publishes, then packs every adapter of `adapters/` that declares `blossom.adapter`, the mock never, with its `build` script, runs its `test` script and builds it again to check the bytes, and writes `public/` with `index.json`, `modules/`, where a plugin in JavaScript is a `.js`, `adapters/<identifier>/<version>/` and `vercel.json`, unsigned. Fails if a published version would change, a version goes back, a revocation is dropped, or a plugin or an adapter fails. |
| `bun run catalog sign --key <path>` | The maintainer, on his Mac | Builds `public/` again from the clean checkout, refuses unless `published/` is the last index signed with the key, kept beside it as `<key>.signed`, shows what changes, waits for him to type the new sequence, signs `public/index.json` into `public/index.sig`, verifies it, and copies both into `published/`. |
| `bun run catalog verify` | The maintainer, before deploying | Checks `public/` with the key Blossom ships: the signature, every module, every file of every package, no file the index does not name, and a sequence above the last published. Refuses while Blossom ships the marker. |
| `bun run catalog key --private <path>` | The maintainer, once | Makes a private key at a path outside the repository, readable by him only, and prints its public half. |

## Publishing, for the maintainer

The steps, from the first key to a revocation, are in "What only the maintainer does" of [the roadmap](../../documentation/roadmap/catalog.md#what-only-the-maintainer-does).
