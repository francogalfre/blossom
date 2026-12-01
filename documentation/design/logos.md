# Logos

A logo tells the user at a glance which product something belongs to. Agents, pipelines and plugins each show their own.

## Where a logo appears

Always inside a tile, never bare. The tile is described in [components.md](components.md).

| Surface | Tile size | What it identifies |
|---|---|---|
| The ear, idle | 20, stacked | Every agent with a session |
| The ear, live | 20 | The agent of the promoted session |
| Toast | 20, at the right edge | The agent the message is about |
| Panel, first strip | 20, stacked | The same agents as the ear |
| Peek, group header | 20 | The agent that owns the sessions below |
| Request, header | 28 | The agent that is asking |
| Request, "also waiting" strip | 20 | The next agent in the queue |
| Detail, header | 28 | The agent of the session |
| Command bar, result | 20 | The agent a result acts on |
| First launch, agents step | 20 | Each agent that can be turned on |
| Settings, Agents | 24 | Each configured agent |

A pipeline shows its logo in a tile wherever a pipeline is named, and a plugin wherever a plugin is named. Neither has a surface yet; when they get one, the same tile and the same sizes apply.

## What a logo is

- **One shape, one color.** A logo is path data for a 24 by 24 box, in the format SVG uses for the `d` attribute. No colors, no gradients, no text set in a font.
- **Tinted by Blossom.** The mark takes the foreground color of the tile, and fills 60% of it.
- **Never altered.** Blossom does not redraw, crop or recolor part of someone's mark.
- **Never state.** A logo and its tile look the same whether the session works, finishes or fails.

Path data, rather than a whole SVG file, is deliberate: Blossom renders something an adapter or a plugin sends, so it accepts only a shape. There is nothing in it to load, run or fetch.

## Where a logo comes from

Blossom looks in this order and uses the first it finds.

1. **Sent by the adapter or the plugin.** Its manifest carries the path data. This is how a private agent, a new product or a plugin brings its own mark.
2. **The catalog.** The manifest names a logo Blossom ships, such as `claude`. This is how the adapter of a well-known product stays small.
3. **Initials.** Up to two letters from the display name. Nothing breaks without a logo.

The two colors of the tile always come from the manifest. The catalog holds shapes only.

## The catalog

The logos Blossom ships. A name is one lowercase word and never changes once published, because adapters refer to it.

Shapes come from [Simple Icons](https://simpleicons.org), pinned at version 16.39.0, unless the Source column names another origin. Simple Icons releases its collection under CC0; two shapes carry a license of their own and every mark stays a trademark of its owner, as [../trademarks.md](../trademarks.md) says. They are in `apps/macos/resources/logos/catalog.json`, one entry per name. The suggested background is the brand color, or a light neutral when the brand color is too dark to show on the black of the notch. The mark is black or white, whichever contrasts more with the background.

### Agents

| Name | Product | Source | Suggested background |
|---|---|---|---|
| `claude` | Claude Code | `claude` | `#D97757` |
| `gemini` | Gemini CLI | `googlegemini` | `#8E75B2` |
| `cursor` | Cursor | `cursor` | `#F2F2F0` |
| `copilot` | GitHub Copilot | `githubcopilot` | `#F2F2F0` |
| `windsurf` | Windsurf | `windsurf` | `#F2F2F0` |
| `cline` | Cline | `cline` | `#F2F2F0` |
| `zed` | Zed | `zedindustries` | `#084CCF` |
| `jetbrains` | JetBrains AI | `jetbrains` | `#F2F2F0` |
| `replit` | Replit Agent | `replit` | `#F26207` |
| `opencode` | OpenCode | `opencode` | `#F2F2F0` |
| `warp` | Warp | `warp` | `#01A4FF` |
| `qwen` | Qwen Code | `qwen` | `#6950EF` |
| `mistral` | Mistral | `mistralai` | `#FA520F` |
| `v0` | v0 | `v0` | `#F2F2F0` |
| `codex` | Codex | OpenAI's official brand assets | `#F2F2F0` |

### Pipelines

| Name | Product | Source | Suggested background |
|---|---|---|---|
| `actions` | GitHub Actions | `githubactions` | `#2088FF` |
| `gitlab` | GitLab CI | `gitlab` | `#FC6D26` |
| `circleci` | CircleCI | `circleci` | `#F2F2F0` |
| `jenkins` | Jenkins | `jenkins` | `#D24939` |
| `buildkite` | Buildkite | `buildkite` | `#14CC80` |
| `bitbucket` | Bitbucket Pipelines | `bitbucket` | `#0052CC` |
| `travis` | Travis CI | `travisci` | `#3EAAAF` |
| `teamcity` | TeamCity | `teamcity` | `#F2F2F0` |
| `drone` | Drone | `drone` | `#F2F2F0` |
| `argo` | Argo | `argo` | `#EF7B4D` |
| `vercel` | Vercel | `vercel` | `#F2F2F0` |
| `netlify` | Netlify | `netlify` | `#F2F2F0` |
| `railway` | Railway | `railway` | `#F2F2F0` |
| `render` | Render | `render` | `#F2F2F0` |
| `codemagic` | Codemagic | `codemagic` | `#F45E3F` |
| `bitrise` | Bitrise | `bitrise` | `#683D87` |
| `fastlane` | fastlane | `fastlane` | `#00F200` |
| `docker` | Docker | `docker` | `#6172FF` |

### Wanted, without a source

These products matter, and either Simple Icons does not carry them at the pinned version or their owner does not allow shipping the mark. Until the owner settles each one, its adapter sends the logo itself or the tile shows initials.

Codex was in this table. The owner decided Blossom ships its logo: the shape is taken from OpenAI's official brand assets, unaltered, and used only to identify Codex. Those assets hold the logo of OpenAI and no mark of Codex alone, so `codex` is the logo of OpenAI. Its outline is unaltered; it is scaled to fill the box like every other shape, without the margin of the official file, and drawn in the foreground color its adapter declares. OpenAI's terms say not to add colors to its logo, so only black or white respects them; [../trademarks.md](../trademarks.md) quotes them. If OpenAI objects, it leaves the catalog and the Codex adapter sends it instead.

| Product | Note |
|---|---|
| Aider, Goose, Devin, Kiro, Roo Code, Continue, Tabnine, Cody, Bolt, Lovable, Grok | No entry |
| Amp | The entry `amp` of Simple Icons is the logo of AMP, the web framework at amp.dev, and `#005AF0` is its color. It is not the mark of the Amp agent, so it does not ship under that name |
| Azure DevOps, AWS CodeBuild | No entry |
| Cloudflare | Simple Icons has it, and Cloudflare asks for written permission before its logo is used |
| Xcode Cloud | Simple Icons has the Xcode icon, and Apple does not let others use its icons without a license |

## Adding a logo to the catalog

1. The mark comes from the product's official assets or from Simple Icons. Never redrawn from memory or traced from a screenshot.
2. Its license or brand guidelines allow shipping it inside an open source app. When they do not, it stays out and the adapter sends it.
3. It is a single shape that reads at 12 points, the size of the mark in a 20 point tile.
4. Its name is one lowercase word, added to the table above in the same change.

## Trademarks

Every logo belongs to its owner. Blossom shows it only to identify that owner's product, next to that product's sessions. It implies no endorsement, and the notice that ships with the app says so. The notice, and the source and license on record of every logo, are in [../trademarks.md](../trademarks.md).
