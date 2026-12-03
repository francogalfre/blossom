# Vercel

A Blossom plugin that shows your latest deployments on Vercel and whether any is building, waiting or failed, read with an access token that Blossom keeps in the Keychain and the plugin never sees.

| Contribution | What it shows |
|---|---|
| Indicator | `Vercel` and what matters at a glance: how many deployments are building or queued and how many projects have a failed latest deployment, such as `1 building, 1 failed`; with none of those, the state of the newest one, such as `Ready`; or `No deployments`, `Needs the network`, `Needs its token`, `Token refused`, `Rate limited`, `Check its team`, `Unreachable`, `Unreadable`, `Answer too large` or `Answered <status>` |
| Panel | The latest deployments, 10 by default and 20 at most, newest first: the project, then `Production` for a production deployment, its branch and its commit, seven characters, when Vercel names them, and its state and how long ago it was created, such as `Ready, 2 hours ago`, with the state of a stage: building, queued, ready, error, and canceled, blocked or deleted as skipped. A link to the page of each deployment on `vercel.com`, `Inspect <project>, <state>`, and Refresh |

A failed deployment counts in the indicator only while it is the latest of its project among those listed: one fixed by a newer deployment is not counted again. How long ago is measured with the time Blossom gives the plugin, which stands still during a call; a deployment created more than five minutes after that time shows its state with no age.

## What it asks for

The network to one host, with a token of the kind `bearer`, and one host it links to. It speaks version 2 of the plugin contract, which names a host a plugin only links to apart from the hosts it reaches, so a Blossom that does not speak version 2 does not load it:

- `api.vercel.com`, which it reads. Blossom adds `Authorization: Bearer <token>` to each request to it, and the plugin never reads the token. This is the token to keep.
- `vercel.com` only as a host it links to, under `links`, which version 2 of the contract adds, so that Blossom opens the links of its panel. It gives no access to the network: the plugin sends no request there and keeps no token for it, and a link opens only while the network of the plugin is on, after you click it, with its whole address shown under it.

It sends nothing: no `POST`, so "Sending with its token" is never asked for. No file and no folder.

Until its network is on it says `Needs the network` and sends nothing. Without a token kept, the request goes without one, Vercel refuses it saying that it is missing, and the plugin says `Needs its token`.

It declares two settings, neither of them a secret:

| Key | Title | Default | What it does |
|---|---|---|---|
| `team` | Team | empty | The ID of a team, `team_…`, sent as `teamId`, or its slug, sent as `slug`, for a token of the whole account that should read a team other than its default one. Letters, digits, `-` and `_` only, 64 at most; anything else sends nothing and shows `Check its team`. A token scoped to a team or a project needs nothing here. |
| `deployments` | Deployments | `10` | How many of the latest to show, from 1 to 20, sent as `limit`. Any other value means 10. |

## What it reads

Of each deployment in the answer it keeps `name`, `projectId`, `readyState`, `created`, `target` and, from `meta`, the first of `githubCommitRef`, `gitlabCommitRef`, `bitbucketCommitRef` and `gitCommitRef` and the first of `githubCommitSha`, `gitlabCommitSha`, `bitbucketCommitSha` and `gitCommitSha`. The name and the branch are made plain by `text::line`: printable ASCII only, every other character a space. A branch longer than 96 characters is left out rather than cut, and a commit is shown only when it is at least seven hexadecimal characters. `projectId` only groups deployments by project and is never shown. `inspectorUrl` becomes a link only when it starts with `https://vercel.com/`, its path holds only letters, digits, `-`, `_`, `.` and `/`, with no `..`, and it is 256 characters at most; otherwise the deployment has no link. Of a refusal it reads only `error.missingToken`. Nothing else of the answer is kept or shown: not the `*.vercel.app` address of a deployment, its creator, its commit message or the message of an error.

## What it sends, and to whom

One `GET` per look, to `https://api.vercel.com/v7/deployments?limit=<deployments>`, with `&teamId=<team>` or `&slug=<team>` when the setting Team is filled, and the header Blossom adds. Nothing it read goes into it.

## Limits

One request per call. Peek asks the indicator about once a minute, sooner only after a command, a grant or a failure; Vercel allows 1 000 requests a minute per user to list deployments, so the plugin keeps no budget. A `429` shows `Rate limited` until the next look, with no retry. A `401` or a `403` that does not say the token is missing shows `Token refused`. An answer past the 1 MiB the host reads shows `Answer too large`; one that is not the documented shape, `Unreadable`; any other status, `Answered <status>`. However many deployments an answer lists, the plugin sorts them by `created` and shows at most the number of its setting.

## What it does not do

- It links to the page of a deployment on `vercel.com`, never to the deployment itself at its `*.vercel.app` address, a host it cannot name in advance.
- It sends no request to `vercel.com`, and needs no token there.
- It never creates, cancels, promotes or deletes a deployment, and asks for no grant to send.
- It reads one page of the list, no other endpoint, no logs, no events and no project settings.

## The API it follows

Read on 2 December 2026:

- [List deployments](https://vercel.com/docs/rest-api/deployments/list-deployments): `GET /v7/deployments`, its parameters `limit`, `teamId` and `slug`, the states of `readyState`, `BLOCKED`, `BUILDING`, `CANCELED`, `DELETED`, `ERROR`, `INITIALIZING`, `QUEUED` and `READY`, the fields kept above, and the keys of `meta` the filters `branch` and `sha` match. The same operation in the OpenAPI description Vercel publishes at `https://openapi.vercel.sh/`, which gives `created` as a number of milliseconds and `meta` as an object of strings.
- [Using the REST API](https://vercel.com/docs/rest-api): the host, `Authorization: Bearer <TOKEN>`, and `teamId` for the resources of a team.
- [Access tokens](https://vercel.com/docs/accounts/access-tokens): the scopes of a token, and that a request without a token gets a `403` with `"missingToken": true`, a wrong or expired one a `403` with `"invalidToken": true`, and too many requests a `429`.
- [Limits](https://vercel.com/docs/limits#rate-limits): "Deployments list per minute", 1 000 a minute per user.

The fixtures in `fixtures` are written by hand in the shape of those pages, with invented projects, identifiers and commits; `missing.json` and `invalid.json` give the `error` object the code of `forbidden`, which the documentation does not name.

## Not verified with real data

No real token was used and Vercel was never called while building it. The order of the list, which the plugin sorts again anyway, the exact body of a refusal beyond the flags above, and which keys of `meta` a deployment of each Git provider carries were not checked against the real API. The Keychain only keeps a token in a build of Blossom signed with a team, so the plugin cannot be tried from end to end in the development build; "Trying it by hand" below is the check, also listed in [checks.md](../../documentation/roadmap/checks.md).

## Build, test and install

```sh
cargo build --package blossom-vercel --target wasm32-unknown-unknown --release
cargo test --package blossom-vercel -- --test-threads=1
```

The tests load the plugin through the real host with a recorded network, a clock set by the test and a token kept in memory: they show the request and its header, that nothing the plugin answers carries the token, what it says without the network or a token, with a refused token, a rate limit, a broken, huge or missing answer, text that hides or reorders itself, a link to another host or of another form, more deployments than asked, and settings that try to reach another address; and they run the battery every plugin passes. To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_vercel.wasm`.

## Trying it by hand

In a build of Blossom signed with a team, since the Keychain refuses a build signed ad hoc:

1. In Vercel, open the Account Tokens page under the settings of your account, `vercel.com/account/tokens`, and create a token. Choose the narrowest scope that holds the deployments you want: one project, or one team with All Projects, rather than Full Account, and a short expiration. Vercel offers no token that can only read, so the scope is what limits it.
2. Add the plugin. Hover the ear: the chip says `Needs the network`.
3. Turn on its network: the chip says `Needs its token`, and the pane lists `api.vercel.com` alone. Under "Token for api.vercel.com", the one field of a token it has, paste the token and press Keep: "A token is kept" shows in the field.
4. Open peek: the chip says what is building, queued or failed, or the state of the newest deployment. Open its panel from the command bar and compare it with the Deployments tab of the dashboard: the same projects, branches, commits and states, newest first. Click a link: the page of that deployment opens in the browser.
5. With a token of the whole account and a team, type the ID or the slug of the team under Team: the panel shows the deployments of that team. Type `a/b`: the chip says `Check its team`. Type `3` under Deployments: three rows.
6. Push a commit and look while it builds: `1 building`. Make a build fail: `1 failed`, until a newer deployment of that project is ready.
7. Revoke the token in Vercel and Refresh: `Token refused`. Press Delete: the field says "No token kept", the chip says `Needs its token`, and Keychain Access no longer lists an item of `Blossom plugin credential` whose account ends in `api.vercel.com`. Remove the plugin: its Keychain item is gone.
