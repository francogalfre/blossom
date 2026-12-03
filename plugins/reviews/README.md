# Reviews

A Blossom plugin that shows the pull requests of GitHub that matter to you now: those waiting for your review, and your own open ones with the state of their checks and their review. It reads them with a personal access token that Blossom keeps in the Keychain and the plugin never sees.

| Contribution | What it shows |
|---|---|
| Indicator | `Reviews` and how many pull requests wait for your review, with how many of yours have failing checks when any do, such as `3 to review, 1 failing` or `Nothing to review`; or `Needs the network`, `Needs its token`, `Check its setting`, `Rate limited`, `Refused by GitHub`, `Unreachable`, `Unreadable` |
| Panel | Two groups, each headed by a chip: "Waiting for your review" and "Yours". Each row is the title of a pull request, cut to 72 characters, its repository and number, how long ago it was last updated, and in its value whether it is a draft; the rows of yours also say whether their checks pass, fail or run, with the state of a stage, and whether the review approved it, asked for changes or is still required. Under each group, a link to each pull request on GitHub. The ten latest updated of each group are shown; the chip says how many there are in all. Refresh at the end |
| Command | `Refresh`, which reads again and opens the panel |

## What it asks for

The network, to one host, and one host it links to. It speaks version 2 of the plugin contract, which names a host a plugin only links to apart from the hosts it reaches, so a Blossom that does not speak version 2 does not load it:

- `api.github.com`, which it reads, sends to, and keeps a token for, of the kind `bearer`: Blossom adds `Authorization: Bearer <token>` to its requests. It asks to send with that token, since its one request is a `POST`; see below why.
- `github.com` only as a host it links to, under `links`, which version 2 of the contract adds: every link of the panel is `https://github.com/<owner>/<name>/pull/<number>`. It gives no access to the network: the plugin sends no request there and keeps no token for it, and a link opens only while the network of the plugin is on, after you click it, with its whole address shown under it.

It asks for no file. Until the network is on it reaches nothing and says `Needs the network`; without a token kept for `api.github.com`, or with the switch "Sending with its token" off, GitHub refuses its request with a 401 and it says `Needs its token`.

**Why a `POST`.** The REST API finds the pull requests in two searches, `GET /search/issues` with `review-requested:@me` and with `author:@me`, but its answer carries neither the checks nor the review of a pull request. Those would need, for each of yours, `GET /repos/<owner>/<name>/pulls/<number>` for its head commit, the check runs and the combined status of that commit, and its reviews: three or four more requests per pull request, where a call of a plugin fits about three in all. The GraphQL API answers both groups, with the checks and the review of each, in one request, and takes every query as a `POST`. So the plugin asks for `sends` and `sendsWithCredential` for `api.github.com`, and the user is told that with "Sending with its token" on it could do whatever the token allows: it sends only the query below, and the token should allow no more than reading.

**The token.** One of these:

- **Fine-grained** (preferred): its resource owner the account or the organization whose pull requests you want, all repositories or those you choose, and the repository permissions `Pull requests: Read-only` and `Commit statuses: Read-only`; `Metadata: Read-only` comes with them. Such a token reads every public repository too. A fine-grained token reaches one owner only, an organization may block such tokens or ask to approve them, and GitHub lists calling the Checks API among what they cannot do, so the checks of a pull request may come back without its check runs.
- **Classic**: no scope reads only public repositories; private ones need `repo`, which also grants writing to them. Prefer a fine-grained token for private repositories.

## Its setting

**Only within**, empty by default for every repository you can see: up to five owners or `owner/name` on GitHub, separated by spaces. An owner becomes the qualifier `user:<owner>` and a repository `repo:<owner>/<name>`, added to both searches; an owner is letters, digits and hyphens, 39 at most, and a name letters, digits, `-`, `_` and `.`, 100 at most, never `.` or `..`. Anything else is left out, so a value cannot become another qualifier, another query or another host. A value with text and nothing usable sends nothing and says `Check its setting`.

## What it reads

No file. Of the answer of GitHub it keeps, for each pull request:

- `title`, made plain by `text::line`, printable ASCII only, every other character a space, and cut to 72 characters with `...`; a pull request without a title left after that is left out;
- `number`, a whole number above zero, or the pull request is left out;
- `repository.nameWithOwner`, only when it has the shape of the setting above; otherwise the row shows only the number and has no link, so an answer can never make a link to another place;
- `updatedAt`, only as `YYYY-MM-DDTHH:MM:SSZ`, said as minutes, hours or days ago against the clock of the host, or left out when it is not that shape or more than five minutes ahead;
- `isDraft`; and for yours `reviewDecision`, one of `APPROVED`, `CHANGES_REQUESTED` and `REVIEW_REQUIRED`, and `statusCheckRollup.state`, `SUCCESS` as passing, `FAILURE` and `ERROR` as failing, `PENDING` and `EXPECTED` as running; any other value says nothing;
- `issueCount` of each search, shown up to 999 and as `999+` past it.

A pull request in a repository that requires no review has no `reviewDecision`, and the row then says nothing of its review. Nothing else of the answer reaches the notch: not a message of GitHub, not a body, not a name of a person.

## What it sends, and to whom

One request per reading, a `POST` to `https://api.github.com/graphql`, with no header of its own; Blossom adds the token and the type `application/json`. The body is always this query:

```graphql
query($waiting: String!, $yours: String!) { waiting: search(query: $waiting, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft repository { nameWithOwner } } } } yours: search(query: $yours, type: ISSUE, first: 20) { issueCount nodes { ... on PullRequest { number title updatedAt isDraft reviewDecision statusCheckRollup { state } repository { nameWithOwner } } } } }
```

with two variables, `waiting`, `is:pr is:open archived:false review-requested:@me sort:updated-desc`, and `yours`, `is:pr is:open archived:false author:@me sort:updated-desc`, each followed by the qualifiers of its setting. `review-requested:@me` includes the requests made to a team you are in, and stops listing a pull request once you reviewed it. Nothing else you type and nothing it read goes into the request. GitHub sees the address of the Mac and the user agent of Blossom, as for any request.

## Limits

**How often.** It reads once each time peek asks for its indicator, about once a minute while peek is open, and on Refresh; opening the panel reuses the last reading. Each reading is one request of one point of the 5 000 an hour GitHub gives a user in GraphQL, shared with everything else that uses the same account: two searches of 20 nodes each, with objects inside them and no connection, which the formula of GitHub counts as one point.

**When GitHub limits it.** A 403 or a 429, which is how GitHub answers a secondary limit, is `Rate limited`; an answer of 200 with errors and no data, which is how it answers the primary limit, is `Refused by GitHub`. After either it sends nothing for a minute, then for twice as long after each further one, up to an hour, Refresh included, and shows the last reading meanwhile; the panel says in how many minutes it asks again. A reading that is not limited ends the wait. It cannot read the headers of the answer of a `POST`, so it does not follow `retry-after` or `x-ratelimit-reset`; the wait above is the one GitHub asks for when those are missing. The wait is kept only while its module is loaded.

**What it shows.** Twenty pull requests of each group read, ten shown; a 401 is `Needs its token`, any other status or a request that fails `Unreachable`, and an answer that is not the JSON above, or is past 1 MiB, `Unreadable`.

## The API it follows

Read on 2 December 2026, and nowhere else; no field name was taken from memory:

- [Forming calls with GraphQL](https://docs.github.com/en/graphql/guides/forming-calls-with-graphql): the endpoint, `POST` for every query, and the token as `Authorization: bearer`.
- [Rate limits and query limits for the GraphQL API](https://docs.github.com/en/graphql/overview/rate-limits-and-query-limits-for-the-graphql-api): 5 000 points an hour, how a query is counted, a primary limit as 200 with an error, a secondary limit as 200 or 403, and to wait at least a minute without `retry-after`.
- [Search in the GraphQL reference](https://docs.github.com/en/graphql/reference/search): `search`, `first`, `type: ISSUE`, `issueCount` and `nodes`.
- [Pulls in the GraphQL reference](https://docs.github.com/en/graphql/reference/pulls): `number`, `title`, `updatedAt`, `isDraft`, `repository`, `reviewDecision` and its three values, and `statusCheckRollup`.
- [Commits in the GraphQL reference](https://docs.github.com/en/graphql/reference/commits): `StatusCheckRollup.state` and the five values of `StatusState`.
- [Repos in the GraphQL reference](https://docs.github.com/en/graphql/reference/repos): `nameWithOwner`.
- [Searching issues and pull requests](https://docs.github.com/en/search-github/searching-on-github/searching-issues-and-pull-requests): `is:pr`, `is:open`, `review-requested`, `author`, `@me`, `archived`, `user` and `repo`.
- [Sorting search results](https://docs.github.com/en/search-github/getting-started-with-searching-on-github/sorting-search-results): `sort:updated-desc`. The plugin also sorts each group by `updatedAt` itself.
- [Search in the REST reference](https://docs.github.com/en/rest/search/search): `GET /search/issues`, 30 requests a minute, and an answer with no checks and no review, which is why it is not used.
- [Managing your personal access tokens](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens) and [Permissions required for fine-grained personal access tokens](https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens): the scopes and permissions above.

## What it does not do

It never approves, comments, merges or changes anything: its one query reads. It does not list pull requests you were mentioned in or assigned to, nor those closed or merged, nor notifications. It does not read more than one page of each search, nor ask GitHub for the checks or the reviews of a pull request one by one. It does not read GitHub Enterprise Server, only `api.github.com`.

## Not verified with real data

No token was used and GitHub was never called while building it. The fixtures in `fixtures` are written by hand in the shape the pages above document, with invented, neutral names: `pulls.json` an answer with both groups, `unauthenticated.json` and `secondary.json` the 401 and the 403, and `limited.json` an answer with errors and no data. What those pages do not say was not checked: the exact body GitHub answers to a request without a token or past a limit, whether several `user:` and `repo:` qualifiers read as any of them, whether `sort:updated-desc` orders a search of the GraphQL API, and what `statusCheckRollup` says to a fine-grained token. "Trying it by hand" below is the check.

## Build, test and install

```sh
cargo build --package blossom-reviews --target wasm32-unknown-unknown --release
cargo test --package blossom-reviews -- --test-threads=1
```

The tests load the plugin through the real host with a recorded network, a token kept in memory and a clock that stands still: they show that the header arrives only with the grant to send with it, that nothing the plugin answers carries the token, that one request answers the indicator and the panel, the body with and without its setting, and that hostile answers, broken JSON, answers past 1 MiB, a 401, a 403, a 500 and an answer of errors are said plainly, and that a limit stops it for a minute and then for two. They also run the battery every plugin passes. To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_reviews.wasm`.

The Keychain is reached only by a signed build of Blossom: a development build that is not signed may be refused, and the pane then says the token was not kept. So, like `plugins/linear`, this plugin cannot be tried from end to end in a development build; see [checks.md](../../documentation/roadmap/checks.md).

## Trying it by hand

In a signed build:

1. On GitHub, create a fine-grained personal access token with `Pull requests: Read-only` and `Commit statuses: Read-only` for the owner you want. Add the plugin and hover the ear: the chip says `Needs the network`.
2. Turn on its network. Under "Token for api.github.com", the one field of a token it has, paste the token and press Keep. The chip says `Needs its token`, since the query is a `POST`.
3. Read the sentence under "Sending with its token", then turn it on. Open peek: the chip says how many pull requests wait for your review. Open its panel and compare both groups with `is:pr is:open review-requested:@me` and `is:pr is:open author:@me` in the search of GitHub; open a link.
4. Push a commit that fails its checks to one of your pull requests: once its checks fail, the chip adds `1 failing` and its row shows the red cross.
5. Set "Only within" to one repository: only its pull requests remain. Set it to `../..`: the chip says `Check its setting`.
6. Turn "Sending with its token" off: `Needs its token` again. Delete the token and remove the plugin: Keychain Access no longer lists an item of `Blossom plugin credential` for it.
