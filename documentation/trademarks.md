# Trademarks

The notice for the logos Blossom ships, and where each one comes from. What a logo is and how it is used is in [design/logos.md](design/logos.md).

This file is the source. A shorter form of it ships inside the app, as `trademarks.txt` in its resources, with the credits two licenses ask for.

## Notice

Blossom shows the logo of a product only to identify that product, next to the sessions of that product. Every logo, and the name it stands for, is a trademark of its owner. Showing it implies no endorsement by that owner and no affiliation with it. The MIT license of Blossom covers the code of Blossom; it grants no right to any of these marks.

## Where the shapes come from

Every shape is in `apps/macos/resources/logos/catalog.json`, as path data for a 24 by 24 box. The SHA-256 of that file is `065e2f4fe5ac0df789abf781caee6a3efe44c4ddd97e220bb7c51d0e65fdf287`; a change to the catalog changes it here too.

**Simple Icons.** All but one are copied, character for character, from [Simple Icons](https://simpleicons.org) version 16.39.0, the package `simple-icons-16.39.0.tgz` of the npm registry, whose SHA-256 is `8100207849683a5f4f7ae633283a67c4f8117a0810cda58492752f17d3b78234`. Simple Icons releases its collection under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). That is not a permission to use the marks:

- CC0 waives copyright and, in its own words, "No trademark or patent rights held by Affirmer are waived".
- The disclaimer of the package says its license does not make every icon CC0, that Simple Icons "cannot be held responsible for any legal activity raised by a brand", and: "We ask that our users seek the correct permissions to use the icons relevant to their project."
- Where an icon has a license of its own, or its brand publishes guidelines, the data file of the package records it. The table below repeats what that file records at the pinned version. "none" means the file records nothing, not that the brand has no terms.

**Codex.** Simple Icons carried the logo of OpenAI and took it out on purpose, in November 2025 ([its pull request 13944](https://github.com/simple-icons/simple-icons/pull/13944)). A maintainer had written that OpenAI's terms "state the permission granted is non-transferrable. We would need to seek permission to share the icon" ([12765](https://github.com/simple-icons/simple-icons/pull/12765)), and a later request to add it again was closed for the same reason ([14096](https://github.com/simple-icons/simple-icons/pull/14096)). The owner of Blossom decided to ship a logo for Codex, as [design/logos.md](design/logos.md) says; whether that decision took this into account is his to say, and it is listed with the decisions taken while he was away in [roadmap/README.md](roadmap/README.md).

The shape is OpenAI's Blossom logo, from the logo kit OpenAI links on its brand page, <https://openai.com/brand/>: the file `OpenAI-logos/SVGs/OAI_OpenAI-Blossom_Black.svg` of <https://cdn.openai.com/brand/openai-logos.zip>, downloaded on 30 November 2026, with SHA-256 `c54e85ab5884228f89f0230dd8effa8d588cad78166fe954135f4afa553222db` for the archive. That kit holds the Blossom logo and the wordmark, and no separate mark for Codex.

The file draws the mark in the middle of a box of 716, about half as wide as the box. Its one path was scaled as a whole, by about 0.0676678, which is 24 over the extent of the mark, and moved by about -12.214 on both axes, so that the mark fills the 24 box as every other shape of the catalog does; coordinates were rounded to four decimals. No point moved relative to another. The margin the file leaves around the mark is not kept, and a tile draws the mark in the foreground color its adapter declares.

It has no open license. It is a trademark of OpenAI, and that brand page is the only permission there is. Among what it says:

- "By using our logos, you agree to our Marks usage terms."
- "Use the logo only when it directly relates to OpenAI services."
- "Use the logo exactly as provided and acknowledge that it belongs to OpenAI."
- Under what not to do: "Use the logo without permission or outside OpenAI's terms.", "Misrepresent your relationship with OpenAI, imply endorsement, or confuse users about sponsorship.", "Use the logo more prominently than your own or in unrelated contexts." and "Place the logo on tangible merchandise, promotional items, or modify it in any way."
- Of the Blossom logo: "DON'T add any colors to the Blossom" and "DO use the established spacing rules".
- "The permission we grant is non-exclusive (we can give it to others) and non-transferrable (you cannot give it to others)."
- "We may terminate permission to use our Marks at any time, and usage must stop promptly."

## The logos

| Name | Product | Simple Icons entry | Where Simple Icons took it | License it records | Guidelines it records |
|---|---|---|---|---|---|
| `cursor` | Cursor | `cursor`, Cursor | <https://cursor.com/brand> | none | none |
| `copilot` | GitHub Copilot | `githubcopilot`, GitHub Copilot | <https://primer.style/foundations/icons/copilot-24> | MIT | none |
| `windsurf` | Windsurf | `windsurf`, Windsurf | <https://windsurf.com/brand> | none | <https://windsurf.com/brand> |
| `cline` | Cline | `cline`, Cline | <https://cline.bot/assets/branding/logos/cline-wordmark-black.svg> | none | none |
| `zed` | Zed | `zedindustries`, Zed Industries | <https://github.com/zed-industries/zed/blob/ccc939124fa2f366b3029926447fd0a0c46a85c7/assets/icons/logo_96.svg> | none | none |
| `jetbrains` | JetBrains AI | `jetbrains`, JetBrains | <https://www.jetbrains.com/company/brand/logos/> | none | <https://www.jetbrains.com/company/brand/> |
| `replit` | Replit Agent | `replit`, Replit | <https://repl.it> | none | none |
| `opencode` | OpenCode | `opencode`, OpenCode | <https://github.com/anomalyco/opencode/blob/1251a870cb384543c150c4a72fb101b55eec971b/packages/identity/mark.svg> | none | none |
| `warp` | Warp | `warp`, Warp | <https://warp.dev> | none | none |
| `qwen` | Qwen Code | `qwen`, QWen | <https://qwen.ai> | none | none |
| `mistral` | Mistral | `mistralai`, Mistral AI | <https://chat.mistral.ai> | none | none |
| `v0` | v0 | `v0`, v0 | <https://v0.dev> | none | none |
| `actions` | GitHub Actions | `githubactions`, GitHub Actions | <https://github.com/features/actions> | none | none |
| `gitlab` | GitLab CI | `gitlab`, GitLab | <https://about.gitlab.com/press/press-kit/> | none | <https://about.gitlab.com/handbook/marketing/corporate-marketing/brand-activation/trademark-guidelines/> |
| `circleci` | CircleCI | `circleci`, CircleCI | <https://circleci.com/press> | none | none |
| `jenkins` | Jenkins | `jenkins`, Jenkins | <https://get.jenkins.io/art/> | CC BY-SA 3.0 | <https://www.jenkins.io/press/> |
| `buildkite` | Buildkite | `buildkite`, Buildkite | <https://buildkite.com/brand-assets> | none | <https://buildkite.com/brand-assets> |
| `travis` | Travis CI | `travisci`, Travis CI | <https://travis-ci.com/logo> | none | none |
| `teamcity` | TeamCity | `teamcity`, TeamCity | <https://www.jetbrains.com/company/brand/logos> | none | <https://www.jetbrains.com/company/brand> |
| `drone` | Drone | `drone`, Drone | <https://github.com/drone/brand/tree/f3ba7a1ad3c35abfe9571ea9c3ea93dff9912955> | none | none |
| `argo` | Argo | `argo`, Argo | <https://github.com/cncf/artwork/blob/c2e619cdf85e8bac090ceca7c0834c5cfedf9426/projects/argo/icon/black/argo-icon-black.svg> | none | none |
| `netlify` | Netlify | `netlify`, Netlify | <https://www.netlify.com/about/#brand-assets> | none | <https://www.netlify.com/about/#brand-assets> |
| `railway` | Railway | `railway`, Railway | <https://railway.app> | none | none |
| `render` | Render | `render`, Render | <https://render.com> | none | none |
| `codemagic` | Codemagic | `codemagic`, Codemagic | <https://codemagic.io> | none | none |
| `bitrise` | Bitrise | `bitrise`, Bitrise | <https://www.bitrise.io/presskit> | none | none |
| `fastlane` | fastlane | `fastlane`, Fastlane | <https://github.com/fastlane/fastlane.tools/blob/19ff41a6c0f27510a7a7879e6944809d40ab382e/assets/img/logo-mobile.svg> | none | none |
| `codex` | Codex | taken out of Simple Icons in 2025 | <https://openai.com/brand/> | none; a trademark of OpenAI | <https://openai.com/brand/> |

Two of them carry a license that asks for credit:

- **GitHub Copilot.** From GitHub's Octicons, part of Primer, under the MIT license, copyright GitHub Inc. The bundled notice carries the full text of that license.
- **Jenkins.** Adapted to one color by Simple Icons from the Jenkins logo, which is by the Jenkins project, <https://jenkins.io>, under [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/). The shape in the catalog stays under that license.

## What was left out, and what was not checked

[decisions/logos.md](decisions/logos.md) says a logo enters the catalog only when its terms allow shipping it. Seven logos of the list the owner approved are known not to meet that, and they are not in the catalog. Simple Icons carries all seven; the words are those of each owner's own page, read on 30 November and 1 December 2026:

- **Claude.** Anthropic's trademark guidelines: "You may only use our trademarks as specifically permitted by us and only in materials we approve beforehand." and "No alterations of our trademarks (changes to color, font, proportion, or otherwise) are permitted."
- **Gemini.** Google's brand guidance lists product icons under "Ask first": "You may be able to use our brand elements for the following uses, but you'll need to submit a request first."
- **Bitbucket.** Atlassian's trademark page, after the uses it allows without asking: "All other usages of the Atlassian logos require the written approval of Atlassian."
- **Vercel.** Its brand page: "All other uses of Vercel marks, including in connection with our vendors and products, software, or applications that utilize our open source code, require prior written permission from us."
- **Cloudflare.** Its trademark guidelines: "Use of the Cloudflare logos (other than the use of Web Badges described below) requires our written permission."
- **Docker.** Its trademark guidelines, after the uses it allows without asking: "All other uses are prohibited except by express written permission, requested in advance, which we may grant or deny in our sole discretion."
- **Xcode.** Apple's guidelines for third parties allow its word marks in a phrase that says what a product is compatible with, "but not the Apple Logo or other Apple-owned graphic symbol/logo".

Leaving them out is the cautious reading, taken while the owner was away, and his to change: each can come back by copying its path from the pinned package. Until then the tile of such a product shows initials, also the tile of the Claude Code adapter of this repository.

Codex is in the catalog although its terms, quoted above, are no more open: the owner of Blossom decided that before any of this was written, and it is his to confirm.

The terms behind the other logos were not read one by one, and some of their pages gave nothing to read. They ship as the list the owner approved in [design/logos.md](design/logos.md) has them. Nobody has asked any owner for permission. When the terms of an owner turn out not to allow it, the logo leaves the catalog.
