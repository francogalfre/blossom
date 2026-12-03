# The landing page is a Next.js app in the monorepo

**Status:** accepted

## Context

Blossom needs a website that shows what it does and how to install it. It changes with the product: the agents it supports, the plugins of the catalog, the install command. Kept in another repository, it would go stale.

## Decision

`apps/landing` is a workspace of the monorepo, a Next.js app with the App Router. It shares no code with the Rust core or with the Swift app, and the rules of layers do not apply to it.

- **Code lives under `src/`, imported through `@/`.** `src/app` holds only routes and the files of Next.js: the layouts, `(marketing)/page.tsx`, `sitemap.ts`, `robots.ts` and `manifest.ts`, which Next.js only finds at the root of `app`. `src/components` holds the components: `layout` (navbar, footer), `ui` (the pieces shared by sections), `scheme` (the color scheme), `seo` (structured data) and `sections`, one folder per section with its `section.tsx` and its own parts. `src/lib` holds what is not a component: links, what search engines read (`seo`), the sprites, the data shared by sections and the color scheme preference. `src/styles` holds `globals.css` and the fonts. Data used by one section stays in its folder.
- **Names follow the repository rule**: one lowercase word, folders for context. The parentheses of a route group and the underscore of a private folder are the exceptions, and only under `apps/landing/src/app`; `next.config.ts` is mandated by Next.js.
- **Tailwind CSS** styles it, through its Turbopack loader. It runs at build time and ships no runtime.
- **Every visual value is a token of `src/styles/globals.css`**: colors, the type scale and the animations. It is the theme of the landing, as `apps/macos/sources/presentation/theme/` is the theme of the app, and the two share nothing. The palette of Tailwind is cleared, so a class can only name a token of the landing.
- **Light and dark** come from `light-dark()` in those tokens. The page follows the system until the reader picks a scheme in the footer, and the choice is kept in the browser.
- **UI SDK** (`@ui-sdk/core`, `@ui-sdk/react`) gives the behavior of the interactive parts, without styles: the questions, the control of the color scheme and the script that sets the scheme before the first paint. Keyboard, focus and ARIA are its work; Tailwind styles its `data-slot` and state attributes. It is a beta, pinned to one version.
- **Motion** (`motion`, pinned) animates what UI SDK does not: entrances as a section scrolls into view, the panels of the notch changing state and the demos that run on their own. Every animation keeps to opacity when the system asks for reduced motion.
- **Inter and Geist Mono** are the typefaces, served by `next/font` from the build, with no request to another host. Inter carries its optical size axis, so a headline draws with its display cut. Geist Mono is the typeface of code in the app.
- **Pictures are drawn in code.** A sprite is rows of characters and a palette in `src/lib/sprites`, drawn as SVG by `src/components/ui/sprite.tsx`. The mockups of the notch are markup, not captures of the app. The only pictures that are files are the landscape behind the agents and the poster of the demo.
- **`public/` holds the files served as they are**, at the root of the workspace, where Next.js requires it, not under `src`: `favicon.ico` and `icon.svg`, the icon of the app without its glow and shadow; `branding/` with the logo, the mark and the sizes of the manifest and of Apple devices; `opengraph.png`, a copy of `documentation/media/social.png`; `media/` with the demo of the page, a muted video under the headline in WebM and MP4 and its poster, and the landscape behind the scene of the agents, tinted with a color of the brand, dithered to 360 pixels wide with a 4 by 4 Bayer matrix and five levels a channel, and drawn pixelated; and `llms.txt`. A change to the icon, the social preview or what the README says Blossom does is a change to these.
- **The logos of the tools come from the catalog of the app.** `src/components/ui/logo.tsx` reads `apps/macos/resources/logos/catalog.json`, the one file of the app the landing imports, and draws a logo as the app does: one shape in a tile, in the two colors its adapter declares, filling 60% of it. Gemini CLI is the exception: the landing draws it in the blue and lilac gradient of the brand on white. The landing shows a logo next to the name of its tool, in the line under the headline, in the section of the agents and in the mockups of the notch; `trademarks.md` says so and says where each shape comes from. Only server components import the catalog, so its shapes reach the browser as the markup of the logos shown.
- **Search engines and assistants read `src/lib/seo`**: `metadata.ts` has the title, description, keywords, canonical address, icons, Open Graph and Twitter card; `structured.ts` the `WebSite` and `SoftwareApplication` of schema.org, which `src/components/seo/structured.tsx` renders as the text of a script, which React escapes. `sitemap.ts` and `robots.ts` are routes of Next.js and allow every crawler, and `public/llms.txt` summarizes the product for language models. The address of the site is `NEXT_PUBLIC_SITE_URL`, with `http://localhost:3000` when it is not set, since no domain is decided.
- **What the page says comes from the README and the guide of each adapter**: the simulation of an agent in `src/components/sections/agents/script.ts` shows only what its adapter reports and answers. The page claims nothing they do not.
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
- The adapters are written twice: their names and logos in `src/lib/data/adapters.ts` and what each one does in the script of the agents. A change to what an adapter does is a change to the page.
- UI SDK is a beta: an update can change its API, and it is raised by hand.
- Where it is deployed is not decided.
