# The landing page is a Next.js app in the monorepo

**Status:** accepted

## Context

Blossom needs a website that shows what it does and how to install it. It changes with the product: the agents it supports, the plugins of the catalog, the install command. Kept in another repository, it would go stale.

## Decision

`apps/landing` is a workspace of the monorepo, a Next.js app with the App Router. It shares no code with the Rust core or with the Swift app, and the rules of layers do not apply to it.

- **Files live next to the page that uses them.** A component, a hook or any other file of a page goes in a folder beside it whose name starts with an underscore, which Next.js keeps out of the routes: `app/_components/navbar.tsx` for the whole site, `app/hero/_components/animation.tsx` for one section. There is no `components` or `hooks` folder at the root of the app.
- **Names follow the repository rule**: one lowercase word, folders for context. The underscore of a private folder is the one exception, and only under `apps/landing/app`; `next.config.ts` is mandated by Next.js.
- **Tailwind CSS** styles it, through its Turbopack loader. It runs at build time and ships no runtime.
- **Every visual value is a token of `app/globals.css`**: colors, the type scale, the size of a cell of the hero and the animations. It is the theme of the landing, as `apps/macos/sources/presentation/theme/` is the theme of the app, and the two share nothing. The palette of Tailwind is cleared, so a class can only name a token of the landing.
- **Light and dark** come from `light-dark()` in those tokens. The page follows the system until the reader picks a scheme in the footer, and the choice is kept in the browser.
- **UI SDK** (`@ui-sdk/core`, `@ui-sdk/react`) gives the behavior of the interactive parts, without styles: the tabs of the agents, the control of the color scheme and the script that sets the scheme before the first paint. Keyboard, focus and ARIA are its work; Tailwind styles its `data-slot` and state attributes. It is a beta, pinned to one version.
- **Inter and Geist Mono** are the typefaces, served by `next/font` from the build, with no request to another host. Inter carries its optical size axis, so a headline draws with its display cut. Geist Mono is the typeface of code in the app.
- **Pictures are drawn in code.** A sprite is rows of characters and a palette in `app/_sprites`, drawn as SVG by `app/_components/sprite.tsx`. The mockups of the notch are markup, not captures of the app. The page has no image file.
- **The logos of the tools come from the catalog of the app.** `app/_components/logo.tsx` reads `apps/macos/resources/logos/catalog.json`, the one file of the app the landing imports, and draws a logo as the app does: one shape in a tile, in the two colors its adapter declares, filling 60% of it. A tool without a shape in the catalog shows its initials in its tile, up to two letters of its name, as the app does. The landing shows a logo next to the name of its tool, in the list of tools, in the tabs of the agents and in the mockups of the notch; `trademarks.md` says so and says where each shape comes from. Only server components import the catalog, so its shapes reach the browser as the markup of the logos shown.
- **What the page says comes from the README**: what each adapter shows, what it answers and how far it was tried. The page claims nothing the README does not.
- **The table of agents is read from the README when the page is built.** `app/_data/adapters.ts` imports `README.md` as text, through a rule of Turbopack in `next.config.ts`, and takes the rows of its table that link to the guide of an adapter, cell for cell. It adds only what the README does not hold, the tile of each tool: whether it is an agent or pipelines, the name of its shape in the catalog and its two colors, as `IncludedAdapter` in `crates/application` declares them. The build fails when a row has no tile or a tile no row, and when the folders of `adapters/` whose `package.json` declares `blossom.adapter` and the rows of the table are not the same. The tabs of the agents are a grid of two columns, filled column by column, so the arrow keys of vertical tabs move down one column and on to the next.
- **The React Compiler** is on, so components are memoized without `useMemo` or `useCallback` written by hand.
- **Cache Components and Partial Prefetching** are on, as Next.js recommends for a new app; every route that reads nothing at request time is prerendered as static HTML.
- **TypeScript is the one of the repository.** `next build` and `lint` run the `tsc` of the root, and `tsconfig.json` extends the root one.
- **The checks of the repository cover it**: oxlint, oxfmt, knip with its Next.js plugin, and the naming check. It has no ESLint.

`bun run landing` runs it. `bun run dev` still runs only the app.

## Consequences

- One change can touch the product and the page that describes it.
- `AGENTS.md` in `apps/landing` is written by `next dev`, which adds its block again when it is removed, so it is committed. It tells an agent to read the documentation Next.js ships in `node_modules/next/dist/docs/` before writing code for this version.
- `next-env.d.ts` and `.next/` are generated and ignored by git.
- `lint` of the landing runs after its `build`, because both write the route types in `.next/`.
- CI checks it in the job of the apps other than `apps/macos`.
- The table of agents is written once, in the README. A new adapter fails the build of the landing until it has a row there and a tile in `app/_data/adapters.ts`, whose colors repeat the ones the core declares in Rust, which the landing cannot read. The build and lint of the landing take `README.md` and the manifests of `adapters/` as inputs in `turbo.json`, so a change to them builds it again.
- UI SDK is a beta: an update can change its API, and it is raised by hand.
- Where it is deployed is not decided.
