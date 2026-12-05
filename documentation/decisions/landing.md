# The landing page is a Next.js app in the monorepo

**Status:** accepted

## Context

Blossom needs a website that shows what it does and how to install it. It changes with the product: the agents it supports, the plugins of the catalog, the install command. Kept in another repository, it would go stale.

## Decision

`apps/landing` is a workspace of the monorepo, a Next.js app with the App Router. It shares no code with the Rust core or with the Swift app, and the rules of layers do not apply to it.

- **Code lives under `src/`, imported through `@/`.** `src/app` holds only routes and the files of Next.js: the layouts, `(marketing)/page.tsx`, `(marketing)/download/page.tsx`, `docs/layout.tsx`, `docs/[[...slug]]/page.tsx`, `api/search/route.ts`, `sitemap.ts`, `robots.ts` and `manifest.ts`, which Next.js only finds at the root of `app`. `src/components` holds the components: `layout` (sticky navbar, navigation menu, mobile menu, 5-column footer), `docs` (Fumadocs provider and static search dialog), `ui` (shared buttons, frames, copyable command box, mark, logos), `seo` (structured data) and `sections`, one folder per section with its parts. `src/lib` holds what is not a component: links, what search engines read (`seo`), the documentation loader and Markdown renderer (`docs`), GitHub star cache (`github.ts`) and the adapter data shared by sections. `src/styles` holds `globals.css` and the fonts. Data used by one section stays in its folder.
- **Documentation at `/docs` uses Fumadocs (`fumadocs-core`, `fumadocs-ui`)** over a custom in-memory source (`src/lib/docs/source.ts`) that reads the Markdown of the repository directly, without adding frontmatter or MDX syntax requirements to it. It publishes the pages written for the people who use Blossom, `documentation/guide/`, the guide of every adapter, `adapters/*/README.md`, and the files of `documentation/` listed in `referenceFiles` of `src/lib/docs/published.ts`, such as the changelog, the glossary and the design system. No decision and nothing of the roadmap is published: they are written for whoever works on Blossom, and stay in the repository. A relative `.md` link goes to its page in `/docs` when that file is published, and to the file on GitHub when it is not; code blocks are highlighted server-side with Shiki, and search runs client-side over the cached static index at `/api/search`.
- **Names follow the repository rule**: one lowercase word, folders for context. Route groups `(marketing)`, private folders `_...`, and Next.js dynamic segments `[slug]` / `[...slug]` / `[[...slug]]` are the exceptions, only under `apps/landing/src/app`; `next.config.ts` is mandated by Next.js.
- **Tailwind CSS** styles it, through its Turbopack loader. It runs at build time and ships no runtime.
- **Every visual value is a token of `src/styles/globals.css`**: the warm light palette, backdrops, the type scale, radii and shadows. It is the theme of the landing, as `apps/macos/sources/presentation/theme/` is the theme of the app, and the two share nothing. The palette of Tailwind is cleared, so a class can only name a token of the landing.
- **Light mode only.** The landing renders in a single light theme (`color-scheme: light`) with warm paper surfaces (`#f7f7f4`, `#f2f1ed`) and charcoal ink (`#26251e`), with no color-scheme switcher.
- **shadcn/ui** gives the interactive parts, on Radix: the navigation menu (`src/components/ui/navigation.tsx`), the mobile menu (`sheet.tsx`) and the list of releases on `/download` (`accordion.tsx`). Its components are copied into `src/components/ui`, written with the tokens of the landing, and `components.json` makes the folder a target of `shadcn add` and of the registries that follow shadcn; a component the CLI writes is renamed to one word before it is kept. `cn` of `src/lib/classes.ts` joins classes with `clsx` and `tailwind-merge`, taught the type scale, the radii and the shadows of the tokens so `text-small` and `text-ink` never cancel each other. Keyboard, focus and ARIA are Radix's work. The Radix packages and `lucide-react` are the versions fumadocs-ui already brings, so the documentation and the page share them. Their motion lives in `globals.css` under `[data-slot]` and `[data-state]`, and Reduce Motion stills it.
- **The documentation stays quiet.** Under the title of a page, one line of text links: copy its Markdown, open it on GitHub and `llms.txt`; no menu of other tools.
- **The page is laid out for phones, tablets and desktops.** Horizontal card rows snap-scroll on small screens and become multi-column grids on desktop; the navigation collapses into a full-screen dialog below `lg`.
- **Motion** (`motion`, pinned) animates subtle scroll reveals while respecting `prefers-reduced-motion` through `MotionPreferences`.
- **Bricolage Grotesque, Geist, Geist Mono and EB Garamond** are the typefaces, served by `next/font` from the build, with no request to another host. Bricolage Grotesque sets headings, Geist sets body copy, Geist Mono sets CLI commands and diffs, and EB Garamond renders editorial previews inside mockups.
- **Character roll animation** on the hero headline uses `slot-text` (`rollBy: "character"`, `direction: "up"`), skipping animation when `prefers-reduced-motion` is set.
- **GitHub stars** in the navbar are fetched on the server with `"use cache"` and `cacheLife("hours")` (`src/lib/github.ts`), wrapped in `<Suspense>`, and degrade cleanly to the icon alone when offline or rate-limited.
- **Visual frames accept mockups, images or video.** `src/components/ui/frame.tsx` wraps warm tokenized backdrops and renders code mockups by default, with optional `image` and `video` props so local assets in `public/` can replace any mockup without changing section layout.
- **`public/` holds the files served as they are**, at the root of the workspace, where Next.js requires it, not under `src`: `favicon.ico` and `icon.svg`, `logos/` with adapter marks, `branding/` with the sizes of the manifest and Apple devices, `opengraph.png`, and `llms.txt`.
- **The logos of the tools come from the catalog of the app.** `src/components/ui/logo.tsx` reads `apps/macos/resources/logos/catalog.json`, the one file of the app the landing imports, and draws a logo as the app does. Only `src/components/ui/symbols.tsx`, a server component, imports the shapes once in the page so the catalog stays out of the JavaScript. The logo garden on `/` displays the first eight tools of `src/lib/data/adapters.ts`.
- **Search engines and assistants read `src/lib/seo`**: `metadata.ts` has the title, description, keywords, canonical address, icons, Open Graph and Twitter card; `structured.ts` the `WebSite` and `SoftwareApplication` of schema.org, which `src/components/seo/structured.tsx` renders as JSON-LD. `sitemap.ts` lists `/` and `/download`, `robots.ts` allows every crawler, and `public/llms.txt` summarizes the product for language models. The address of the site is `NEXT_PUBLIC_SITE_URL`, with `http://localhost:3000` when it is not set.
- **`next.config.ts` sends the security headers**: a Content Security Policy that only allows the site itself and forbids framing, HSTS, the cross-origin opener policy and the usual others.
- **The React Compiler** is on, so components are memoized without `useMemo` or `useCallback` written by hand.
- **Cache Components and Partial Prefetching** are on; every route that reads nothing at request time is prerendered as static HTML.
- **TypeScript is the one of the repository.** `next build` and `lint` run the `tsc` of the root, and `tsconfig.json` extends the root one.
- **The checks of the repository cover it**: oxlint, oxfmt, knip with its Next.js plugin, and the naming check. It has no ESLint.

`bun run landing` runs it. `bun run dev` still runs only the app.

## Consequences

- One change can touch the product and the page that describes it.
- `AGENTS.md` in `apps/landing` is written by `next dev`, which adds its block again when it is removed, so it is committed.
- `next-env.d.ts` and `.next/` are generated and ignored by git.
- `lint` of the landing runs after its `build`, because both write the route types in `.next/`.
- CI checks it in the job of the apps other than `apps/macos`.
- An agent is written in the README and in `src/lib/data/adapters.ts`. `src/lib/data/included.ts` reads the table of the README as text, through a rule of Turbopack in `next.config.ts`, and fails the build when the table, that list and the folders of `adapters/` whose `package.json` declares `blossom.adapter` disagree.
- A component added from a registry of shadcn arrives with its own colors and a file name of several words: it is renamed and moved to the tokens before it is kept.
- Where it is deployed is not decided.
