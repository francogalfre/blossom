# Study: signing in to a service instead of pasting a token

## Goal

Say whether a plugin that reads GitHub, Vercel, Linear, Sentry, Jira or GitLab can get its token from a "Sign in with …" button, an OAuth flow in the browser, instead of a token the user creates on the service's website and pastes into the Plugins pane, as [../decisions/credentials.md](../decisions/credentials.md) has it today. And whether the OAuth flow of the official remote MCP servers of those services, with its dynamic registration of clients, could be that button.

The constraints are Blossom's own: no server of its own, an open source binary that cannot keep a secret, a plugin that never sees the token, the Rust core that decides everything, and the platform that only opens the browser and receives the redirect. Nothing here is decided; the last sections list what the maintainer decides.

## How it was researched

No application was registered, no account was created and nobody signed in to any service. Every statement comes from reading, on 2 December 2026:

- the public documentation of each service, linked where it is used;
- the specification of MCP, current version `2026-07-28` ([versioning](https://modelcontextprotocol.io/specification/versioning)), and RFC 8252, RFC 8628 and the OAuth 2.1 draft;
- the public metadata documents of the MCP servers, fetched with a plain `GET` and no credential;
- this repository at `origin/main`, commit `68879ee9`.

"The Keychain of an ad hoc build" was then tested on a Mac, with throwaway keychains and builds, as that section says.

A statement marked *documented* links the page. One marked *source* names a file of this repository or of an open repository. One marked *tested* is a public, unauthenticated metadata document fetched on 2 December 2026, or a result of the experiment of the Keychain; nothing else was run. One marked *supposed* is an inference and is not confirmed.

## What Blossom has today

- A manifest declares, per host, a credential of a closed list of kinds, `bearer`, `token`, `authorization` or `api_key`; the user types the token, the core keeps it through the port `CredentialStore`, which the app implements over the Keychain as `CredentialKeeper`, and the host adds the header to a request to that exact host after every check, to a `GET` always and to a `POST` only with "Sending with its token" (*source*: [../architecture/plugins.md](../architecture/plugins.md), "Credentials"; [../decisions/credentials.md](../decisions/credentials.md)).
- [credentials.md](credentials.md) left "OAuth flows, refreshing a token, several accounts per host" out of scope.
- `plugins/linear` sends a personal key as `Authorization: <key>` in a `POST` to `api.linear.app/graphql`, so it needs the switch to send with its token; whether a personal key can be made read-only was not checked (*source*: [../../plugins/linear/README.md](../../plugins/linear/README.md)).
- The Keychain item lives in the data protection keychain, `kSecUseDataProtectionKeychain`, with interaction not allowed (*source*: `apps/macos/sources/platform/keychain/keychain.swift`). Blossom is signed ad hoc, `CODE_SIGN_IDENTITY: "-"` and no entitlements (*source*: `apps/macos/project.yml`; [../decisions/signing.md](../decisions/signing.md)). See "The Keychain of an ad hoc build" below: today no build Blossom publishes can keep a token, pasted or not.

## Findings per platform

What a desktop app without a server needs from a service is one of three things: an authorization code flow with PKCE that a **public client** completes without `client_secret`; a **device flow** that needs no secret; or a secret the service itself says may ship in the binary. And a redirect it can receive: a loopback address, `http://127.0.0.1:<port>`, or a scheme of its own such as `blossom://`.

### GitHub

- **The code flow always takes the secret.** The exchange at `github.com/login/oauth/access_token` marks `client_secret` required, for OAuth Apps and for GitHub Apps (*documented*: [authorizing OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps); [generating a user access token for a GitHub App](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app)). PKCE is supported since July 2025, `S256` only, and "GitHub does not distinguish between public and confidential clients" (*documented*: [changelog, 14 July 2025](https://github.blog/changelog/2025-07-14-pkce-support-for-oauth-and-github-app-authentication/)).
- **GitHub says to ship the secret.** "If your app is a public client (a native app that runs on the user's device, CLI utility, or single-page web application), you cannot secure your client secret. You will have to ship the client secret in the application's code, and you should use PKCE", and "anyone can reuse your app's client ID to sign in" (*documented*: [best practices for creating an OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/best-practices-for-creating-an-oauth-app)). So the secret in an open source binary is what GitHub expects; it is public, and it proves nothing.
- **The device flow needs no secret**, "The `client_secret` is not needed for the device flow", and must be turned on in the app's settings, "Enable Device Flow"; a code lives 900 seconds (*documented*: authorizing OAuth apps). GitHub discourages it: "do not enable the device flow for your application unless you are using the app in a constrained environment (CLIs, IoT devices, or headless systems)", since "an attacker can use the device flow to remotely impersonate your app as part of a phishing attack", and prefers the code flow with PKCE (*documented*: best practices).
- **Loopback with any port, for an OAuth App.** "The `redirect_uri` does not need to match the port specified in the callback URL for the app" (*documented*: authorizing OAuth apps). The pages of GitHub Apps say nothing of loopback ports (*supposed*: the same rule). Custom schemes are not mentioned anywhere (*supposed*: not accepted). An OAuth App registers up to ten redirect URIs since August 2026 (*documented*: [changelog, 14 August 2026](https://blog.github.com/changelog/2026-08-14-multiple-redirect-uris-and-token-refresh-for-oauth-apps/)).
- **Lifetime.** A GitHub App user token lives eight hours with a refresh token of six months (*documented*: [refreshing user access tokens](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/refreshing-user-access-tokens)). OAuth Apps gained the same, opt-in with `offline_access` and "enabled by default for all new applications" (*documented*: changelog, 14 August 2026). A refresh needs `client_secret` "unless the token was generated using the device flow", and rotates: the old pair stops working (*documented*: authorizing OAuth apps; refreshing user access tokens).
- **Scopes are coarse on an OAuth App.** `repo` "Grants full access to public and private repositories"; no read-only scope covers private repositories (*documented*: [scopes for OAuth apps](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)). A GitHub App asks fine-grained permissions such as Actions, Contents or Pull requests in read only, and its user token "only has permissions that both the user and the app have" (*documented*: generating a user access token). But an organization's resources need the app "installed on that organization" (*documented*: [authenticating on behalf of a user](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/authenticating-with-a-github-app-on-behalf-of-a-user)), and the notifications endpoints are not among those a GitHub App user token can call (*documented*: [endpoints available for GitHub App user access tokens](https://docs.github.com/en/rest/authentication/endpoints-available-for-github-app-user-access-tokens)).
- **Registration.** Any account or organization registers one, up to 100; no review is described (*documented*: [creating an OAuth app](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app)). That it is free is not stated (*supposed*: it is).
- **Revoking from the app** takes the client identifier and the secret as Basic authentication (*documented*: [OAuth authorizations API](https://docs.github.com/en/rest/apps/oauth-applications)); with the shipped secret that works. The user revokes in the settings of the account (*documented*: [token expiration and revocation](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/token-expiration-and-revocation)).
- **Limits.** Ten tokens per user, application and scope; past that the oldest is revoked (*documented*: authorizing OAuth apps). 5 000 requests an hour authenticated against 60 without (*documented*: [rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)).

### GitLab

- **A public client works.** PKCE lets "public clients" exchange the code "without requiring access to the _Client Secret_ at all", and the example exchange sends `client_id`, `code`, `redirect_uri` and `code_verifier` only (*documented*: [OAuth 2.0 identity provider API](https://docs.gitlab.com/api/oauth2/)). An application is registered non-confidential: "Non-confidential applications (such as native mobile apps and Single Page Apps) might expose client credentials" (*documented*: [applications API](https://docs.gitlab.com/api/applications/)). The metadata of `gitlab.com` lists only `client_secret_basic` and `client_secret_post` as methods of the token endpoint, not `none` (*tested*: `https://gitlab.com/.well-known/oauth-authorization-server`); that the documented exchange without a secret works anyway is *supposed*.
- **Device flow** generally available since GitLab 17.9, on GitLab.com and self-managed, polled with `client_id` and no secret (*documented*: OAuth 2.0 API).
- **Redirect.** "For production, use HTTPS for your `redirect_uri`. For development, GitLab allows insecure HTTP redirect URIs", matched exactly (*documented*: OAuth 2.0 API). A loopback address with any port and a custom scheme are not documented (*supposed*: a fixed `http://127.0.0.1:<port>` must be registered).
- **Lifetime.** Two hours by default (*documented*: [GitLab as an OAuth provider](https://docs.gitlab.com/integration/oauth_provider/)); refreshing rotates both tokens, and the documented refresh of a PKCE client sends no secret (*documented*: OAuth 2.0 API).
- **Scopes.** `read_api`, "read access to the API, including all groups and projects", covers pipelines, merge requests and issues; `read_user` the profile (*documented*: GitLab as an OAuth provider).
- **Registration.** A user, a group or an administrator registers an application, with no review described (*documented*: GitLab as an OAuth provider). An application exists on one instance, so a self-managed GitLab needs its own (*supposed*).
- **Revoking.** `POST /oauth/revoke`; the example sends the secret, and whether a non-confidential application may omit it is not stated (*documented*: OAuth 2.0 API).

### Linear

- **A public client works, and refreshes without a secret.** In the PKCE exchange `client_secret` is "(optional)"; access tokens are "valid for 24 hours"; every application moved to refresh tokens on 1 April 2026, each "expires 30 days after issuance"; and "If your access token was generated using PKCE, you can simply pass `client_id` as a parameter" to refresh (*documented*: [OAuth 2.0 authentication](https://linear.app/developers/oauth-2-0-authentication)).
- **No device flow** is documented (*supposed*: none).
- **Redirect.** Redirect URIs are "absolute HTTP or HTTPS" URLs, one to 32 (*documented*: [OAuth app manifests](https://linear.app/developers/oauth-app-manifests)), so no `blossom://`. How a loopback port is matched is not stated (*supposed*: exactly, so fixed ports are registered).
- **Scope.** `read`, "Read access for the user's account. This scope will always be present" (*documented*: OAuth 2.0 authentication). So a token asked with `read` alone cannot write, which a personal key may not promise.
- **Registration.** An application belongs to a workspace, and `distribution` decides whether it is "installable by other workspaces"; the default is private (*documented*: OAuth app manifests). Review and cost are not stated.
- **Revoking.** `POST https://api.linear.app/oauth/revoke` with the token in the body (*documented*: OAuth 2.0 authentication); that it needs no secret is *supposed*.
- **The header changes.** An OAuth token goes as `Authorization: Bearer <token>`, a personal key without `Bearer` (*documented*: [GraphQL, authentication](https://linear.app/developers/graphql)).

### Sentry

- **Code flow.** Authorization code with PKCE "strongly recommended for all OAuth clients"; every example of the exchange and of a refresh sends `client_secret` (*documented*: [API authentication](https://docs.sentry.io/api/auth/)). Whether a public client may leave it out is not stated (*supposed*: it may not).
- **Device flow** documented, `https://sentry.io/oauth/device/code/` then `https://sentry.io/oauth/token/`, with only `client_id` and `device_code` (*documented*: API authentication). The new Sentry command line registers a "Public" application for it (*documented*: [cli.sentry.dev, self-hosted](https://cli.sentry.dev/self-hosted/)).
- **Lifetime.** "Access tokens expire after 30 days"; the refresh example sends the secret (*documented*: API authentication). So a token from the device flow may need a new sign-in every 30 days (*supposed*).
- **Scopes.** `org:read`, `project:read`, `event:read` for reading; "The access token only provides access to the specific organization the user selected during the OAuth flow" (*documented*: API authentication; [permissions](https://docs.sentry.io/api/permissions/)).
- **Hosts.** `sentry.io`, and `us.sentry.io` or `de.sentry.io` per region (*documented*: [API reference](https://docs.sentry.io/api/)). A self-hosted Sentry needs its own application (*documented*: cli.sentry.dev). A plugin declares its hosts exactly, so it would name the regions it reads.
- **Registration.** A public integration starts unpublished, and then "the only Sentry organization that will be able to see or install it will be the organization that created the integration"; publishing goes through review (*documented*: [public integrations](https://docs.sentry.io/organization/integrations/integration-platform/public-integration/)). Where a plain OAuth application for the device flow is registered, and whether other organizations can use it unreviewed, is not stated (*supposed*).

### Vercel

- **A public client works.** Sign in with Vercel is generally available since November 2025; an application can use the client authentication `none`, "For public, unauthenticated, non-confidential clients", PKCE with `S256` is required, and `client_secret` is "Optional … Omit this parameter if client authentication is set to `none`" (*documented*: [Sign in with Vercel](https://vercel.com/docs/sign-in-with-vercel), [authorization server API](https://vercel.com/docs/sign-in-with-vercel/authorization-server-api)).
- **A device endpoint** is advertised, `https://api.vercel.com/login/oauth/device-authorization` (*documented*: [OpenID configuration](https://vercel.com/.well-known/openid-configuration)); no guide covers it for third parties.
- **Lifetime.** Access tokens one hour; the refresh token, with `offline_access`, "lasts for 30 days and rotates each time it's used" (*documented*: [tokens](https://vercel.com/docs/sign-in-with-vercel/tokens)).
- **The API is not open yet.** Scopes only shape the identity token, and "Permissions for issuing API requests and interacting with team resources are currently in private beta"; when open, read-only permissions such as Deployments and Projects exist (*documented*: [scopes and permissions](https://vercel.com/docs/sign-in-with-vercel/scopes-and-permissions)). Today a token tells who the user is and reads nothing else (*supposed*, outside the beta).
- **Redirect.** The guide registers `http://localhost:3000/api/auth/callback` for development (*documented*: Sign in with Vercel); a loopback port and a custom scheme are not stated.
- The older integrations take a secret and are for "the server side" (*documented*: [Vercel API integrations](https://vercel.com/docs/integrations/create-integration/vercel-api-integrations)); they do not fit.

### Atlassian (Jira Cloud)

- **No flow without a secret.** OAuth 2.0 (3LO) "supports the code grant flow only", `client_secret` is required for the exchange and the refresh, and neither PKCE nor a device flow is documented; Atlassian writes that "this is preventing people from using OAuth 2.0 (3LO) for standalone mobile apps" and Electron apps (*documented*: [OAuth 2.0 (3LO) apps](https://developer.atlassian.com/cloud/jira/platform/oauth-2-3lo-apps/)). In February 2026 it asked external clients to "be configured as confidential clients where supported" (*documented*: [OAuth changelog](https://developer.atlassian.com/cloud/oauth/changelog/)).
- **The rest, for reference.** Rotating refresh tokens with `offline_access`, which expire after 90 days without use; requests go to `https://api.atlassian.com/ex/jira/{cloudid}/…`, not the site; an app is private until sharing is turned on, and users are warned when it was not reviewed; an app that stores personal data must report it every 7 days (*documented*: OAuth 2.0 (3LO) apps; [user privacy guide](https://developer.atlassian.com/cloud/jira/platform/user-privacy-developer-guide/)). Read scopes: `read:jira-work`, `read:jira-user` (*documented*: [scopes](https://developer.atlassian.com/cloud/jira/platform/scopes-for-oauth-2-3LO-and-forge-apps/)).
- **The token to paste stays.** API tokens with scopes expire in 1 to 365 days, and a scoped one is called through `api.atlassian.com` (*documented*: [manage API tokens](https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/)). It is sent as Basic `email:token`, which the closed list of kinds lacks; `basic` is an open question of [credentials.md](credentials.md).

### Summary

| Service | Without a secret | Redirect | Token / refresh | Least to read | What is registered |
|---|---|---|---|---|---|
| GitHub | Device flow only; the code flow with the secret shipped, as GitHub says | Loopback, any port | 8 h / 6 months, refresh without secret only from the device flow | GitHub App, read permissions; OAuth App needs `repo`, full access | An OAuth App or GitHub App, by any account |
| GitLab | Code with PKCE, and device flow | Exact; loopback not documented | 2 h / rotating, no secret | `read_api` | A non-confidential application, per instance |
| Linear | Code with PKCE | HTTP or HTTPS, exact | 24 h / 30 days, refresh with `client_id` | `read` | An application in a workspace, public distribution |
| Sentry | Device flow | Not needed for the device flow | 30 days / refresh with secret | `org:read`, `project:read`, `event:read` | An application; publication reviewed |
| Vercel | Code with PKCE, `none`; device endpoint | `localhost` shown | 1 h / 30 days rotating | API permissions in private beta | An app in a team |
| Atlassian | None | Any URL | Not stated / 90 days idle, with secret | `read:jira-work` | A 3LO app, shared, reviewed or warned |

## The idea of the MCP

### What the specification asks

- MCP `2026-07-28` builds on OAuth 2.1: the server MUST publish Protected Resource Metadata, the client discovers the authorization server from it, MUST use PKCE with `S256` and MUST send `resource`, naming the MCP server, in the authorization and token requests (*documented*: [authorization](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)).
- **The token is for the MCP server only.** "MCP servers MUST validate that access tokens were issued specifically for them as the intended audience", and "MUST NOT accept or transit any other tokens" (*documented*: authorization). Token passthrough is forbidden (*documented*: [security best practices](https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices)).
- **Dynamic registration is now deprecated** in favour of Client ID Metadata Documents: the client's identifier is an `https` URL to a JSON document with its name and redirect URIs, which the authorization server fetches; the order is pre-registered client, then that document, then dynamic registration, then asking the user (*documented*: [client registration](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization/client-registration)). A document is a static file; it needs an `https` address, not a server that runs code.

### (c) Who has an official remote MCP server today

| Service | Address | Authorization server | Registration | `none` | Status |
|---|---|---|---|---|---|
| GitHub | `https://api.githubcopilot.com/mcp/` | `github.com/login/oauth` | None: each client brings its own GitHub app, or a token | Not listed | Generally available ([changelog, 4 September 2025](https://blog.github.com/changelog/2025-09-04-remote-github-mcp-server-is-now-generally-available/)) |
| GitLab | `https://gitlab.com/api/v4/mcp` | `gitlab.com` itself | Dynamic, scope `mcp` | No | Generally available since 19.5, every tier ([MCP server](https://docs.gitlab.com/user/model_context_protocol/mcp_server/)) |
| Linear | `https://mcp.linear.app/mcp`, and `/mcp/readonly` | `mcp.linear.app`, its own | Dynamic and metadata documents | Yes | Not labelled ([MCP](https://linear.app/docs/mcp)) |
| Sentry | `https://mcp.sentry.dev/mcp` | `mcp.sentry.dev`, its own | Dynamic and metadata documents | Yes | Not labelled ([mcp.sentry.dev](https://mcp.sentry.dev/)) |
| Vercel | `https://mcp.vercel.com/` | `vercel.com` | Metadata documents, or clients Vercel reviewed | Yes | Not labelled ([Vercel MCP](https://vercel.com/docs/mcp/vercel-mcp)) |
| Atlassian | `https://mcp.atlassian.com/v2/mcp` | `mcp.atlassian.com`, its own | Dynamic | Yes | Generally available since February 2026 ([getting started](https://developer.atlassian.com/cloud/rovo-mcp/guides/getting-started/)) |

The issuers, endpoints and methods are *tested*: the `.well-known` metadata of each server, fetched on 2 December 2026. The GitHub server: "Dynamic Client Registration is NOT supported by Remote GitHub MCP Server at this time" (*source*: [`docs/host-integration.md`](https://github.com/github/github-mcp-server/blob/main/docs/host-integration.md) of `github/github-mcp-server`, main branch on 2 December 2026). Vercel: "Vercel MCP supports clients that use CIMD or that have been reviewed and approved by Vercel" (*documented*: Vercel MCP). Atlassian: an organization's administrators decide which domains may connect over OAuth, `localhost` and `127.0.0.1` among the defaults (*documented*: [Rovo MCP server domains](https://support.atlassian.com/security-and-access-policies/docs/available-atlassian-rovo-mcp-server-domains/)).

### (a) Reusing only their sign-in, to call the normal API

- **Linear, Sentry and Atlassian run a separate authorization server on the MCP host** (*tested*: issuer `https://mcp.linear.app`, `https://mcp.sentry.dev`, `https://mcp.atlassian.com`), not the one of their API. Sentry's documents its design: "two completely separate OAuth providers", "MCP clients never see Sentry tokens directly" (*source*: [`docs/cloudflare/oauth-architecture.md`](https://github.com/getsentry/sentry-mcp/blob/main/docs/cloudflare/oauth-architecture.md) of `getsentry/sentry-mcp`, main branch). So its token does not open `sentry.io/api`. For Linear and Atlassian nothing says so either way (*supposed*: the same, given a separate issuer and the rule of audience).
- **GitHub and GitLab use their usual authorization server**, so their tokens are ordinary ones. GitHub offers no registration, so nothing is saved: Blossom still needs its own app. GitLab registers dynamic clients for the scope `mcp`; whether such a client may ask `read_api` is not stated (*supposed*: no), and GitLab already lets a public client sign in without MCP.
- **Vercel** writes, for its enterprise managed tokens only, that the `resource` "currently" does not restrict the token to the API or MCP (*documented*: Vercel MCP). Relying on it for the API would rest on a behaviour Vercel calls current, outside its documented use.
- **Verdict: no.** Where it would help, the token is bound to the MCP server by the specification and, for Sentry, by design; where the token is ordinary, the service already has a better documented path. Registering through someone's MCP server to reach another API also goes against what the server was registered for (*supposed*: the terms of each were not read).

### (b) A plugin that speaks MCP instead of the API

- **What it would gain.** One sign-in for four services without registering an app with each (Linear, Sentry, Atlassian, GitLab), and for Linear a server-side read-only endpoint, `/mcp/readonly`, which "only ever exposes read tools" (*documented*: Linear MCP). For Jira it is the only OAuth flow without a secret.
- **What it would lose.**
  - Tools are made for a model: their names, inputs and answers may change with any release of the server, with no version a plugin can pin (*supposed*: none of the six documents a stable schema of its tools).
  - Answers are text for a model to read; a plugin draws blocks from fields, and would parse prose (*supposed*: the answers were not read, which needs signing in).
  - Every call is a JSON-RPC `POST` with the token, so each plugin needs "Sending with its token", which today means "everything the token allows".
  - Streamable HTTP may answer as `text/event-stream` and versions are negotiated per request (*documented*: [versioning](https://modelcontextprotocol.io/specification/versioning)); the host's `fetch` returns one body, so a plugin would carry a small client of its own.
  - Rate limits of the MCP servers are not documented, and GitHub's, Vercel's and Atlassian's admit only some clients.
- **Verdict:** not as the base. Kept as one option for Jira, under "Decisions".

## How it would fit Blossom

### The contract

- **A closed list of providers in the core, not endpoints in the manifest.** As the kinds of a credential are a closed list, a provider is an entry of the core: its issuer, its authorization, token, device and revocation endpoints, the flow, the client identifier, the hosts its token is valid for, how the token is sent (`bearer` for all six), and the scopes a plugin may ask, read-only ones. A manifest never names an endpoint, so a plugin cannot point a "Sign in with GitHub" at a page of its own.
- **The manifest names the provider and the scopes** on the credential it already declares, for example `{ "host": "api.linear.app", "signIn": { "provider": "linear", "scopes": ["read"] } }`. The core refuses the manifest when the host is not one of the provider's, or a scope is not in its list.
- **Who brings the client identifier: Blossom.** The maintainer registers one app per provider and its identifier is compiled in, as the catalog's key and address are. A plugin's own app would put the plugin author's name on the consent page and give each plugin a new place to steal from; a user's own app, as Atlassian would need, is a step most users will not take. A self-hosted GitLab or Sentry, whose host a manifest cannot name today, stays out.
- **Flow.** Code with PKCE and a loopback redirect where the service accepts a public client (GitLab, Linear, Vercel), with the shipped secret for GitHub as GitHub documents; the device flow where nothing else works without a secret (Sentry). The core builds the request, the verifier, `state` and, where advertised, checks `iss` in the answer; the platform opens the address in the default browser and gives back what reached the redirect. The listener on `127.0.0.1` takes a port the system chooses where the service accepts any port (a GitHub OAuth App, as RFC 8252 asks), and one of a few registered ports elsewhere (*supposed*: until tried); it answers one request and closes. `blossom://` is not used: Linear refuses it, the others do not document it.
- **Where it lives.** The refresh token is the secret: one Keychain item per plugin and host, as now. The access token stays in memory and is refreshed before it ends. A refresh that rotates is written before the old one is dropped, and only one refresh runs per plugin and host, since a second would spend a token already replaced.
- **Removing.** Removing a plugin, adding a module over it, or a manifest that drops the credential, call the provider's revocation endpoint where it has one that needs no more than Blossom holds (Linear, GitLab, GitHub with the shipped secret), then delete the item. Where revocation cannot be called, the pane says where the user revokes it, with the address of the service's page.
- **What the user sees.** Under the network switch, in place of the field: "Sign in to Linear", then "Signed in to Linear as <name>, read only. Sent only to api.linear.app", "Sign out". The scopes asked, written as the service names them, before the button. The name, when the provider gives one, is the only thing about the account the state keeps.
- **Sending with its token stays a switch of its own.** With `read` the token cannot write on Linear, and the sentence can say so; with GitHub's `repo` it can, and the sentence stays as it is.

### New threats

| Threat | Mitigation |
|---|---|
| A plugin declares a fake issuer to fish a password | The manifest names a provider of the core's list; endpoints never come from a plugin; the page opens in the user's own browser, where the address bar shows the service, not in a view of Blossom (RFC 8252, §8.12, [rfc8252](https://www.rfc-editor.org/rfc/rfc8252.html)) |
| Another app claims `blossom://` and receives the code | No custom scheme; RFC 8252 warns that "multiple apps can typically register the same scheme" (§8.1). If one is ever needed, PKCE makes a stolen code useless without the verifier (§6) |
| A local process takes the loopback port, or posts a forged redirect | The port is chosen by the system and open only during the sign-in; `state` and `iss` are checked; PKCE makes an intercepted code worthless. [../decisions/socket.md](../decisions/socket.md) rejected a long-lived loopback port for the hooks; this one lives for one sign-in |
| A plugin asks for more than it reads | The scopes of each provider are a list of the core, read-only ones; the pane shows them before signing in |
| The shared client identifier is abused and the service blocks it for everyone | Identifiers are public by design (GitHub: "anyone can reuse your app's client ID"); each provider is one entry that a release can change; the pasted token stays as the fallback in the same pane |
| The device flow is used to phish a code on Blossom's name | RFC 8628, §5.4 ([rfc8628](https://www.rfc-editor.org/rfc/rfc8628.html)): the code is shown only in Blossom, right after the user pressed the button, and the pane says to enter it only then. Used only where nothing else works (Sentry) |
| A refresh token is copied from the Mac | Refresh tokens rotate on Linear, GitLab, Vercel and GitHub, so a copy fails once the original is used; OAuth 2.1 requires rotation or binding for public clients ([draft-ietf-oauth-v2-1](https://datatracker.ietf.org/doc/draft-ietf-oauth-v2-1/), §4.3.1) |
| A host answers with a new token in a body the plugin reads | As today ([credentials.md](credentials.md), "Threats"): the host already holds the token. The token endpoint is never a host a plugin may ask for |

## The Keychain of an ad hoc build

### What fails today

The data protection keychain takes its access groups from the program's entitlements, and "These entitlements must be authorized by a provisioning profile" (*documented*: [TN3137](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains)). An ad hoc build has none, so every write answers `errSecMissingEntitlement`, which `Keychain.count` and `deleteAll` already treat as "nothing kept" (*source*: `keychain.swift`; [../decisions/credentials.md](../decisions/credentials.md), "Consequences"). The pane only says "Not kept: a token is one word, and the Keychain must be open." (*source*: `apps/macos/sources/presentation/settings/plugins/credential.swift`). So today a pasted token is not kept in any build Blossom publishes, and `plugins/linear` cannot work from a release. OAuth would not change that.

The file-based keychain needs no entitlement, and is what `SecItem` targets without `kSecUseDataProtectionKeychain`; it "uses access control lists (`SecAccess`)", and it "is on the road to deprecation. It's not officially deprecated, but some of the APIs surrounding it are" (*documented*: TN3137). "Ad hoc signed code … has a DR but it's tied to that specific version of the code" (*documented*: [TN3127](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements)). The question was whether a certificate of the maintainer's own, which gives every build the same designated requirement, lets one version read what the previous one kept. **It does not.**

### How it was tested

On 2 December 2026, on a Mac with Apple silicon, macOS 26.3.1 (25D771280a), Xcode 26.5 (17F42), Swift 6.3.2, and OpenSSL 4.1.0 for the certificate. The sources read are Apple's Security at commit `db15acbe` of [apple-oss-distributions/Security](https://github.com/apple-oss-distributions/Security) (*source* below means that repository unless another is named) and Sparkle 2.10.1.

- **Two builds.** One Swift program, built twice with one string constant changed, so the code differs and the identifier, `dev.blossom.study`, is the same. Each build ran as a loose executable and inside a `Probe.app` whose `CFBundleIdentifier` is that identifier. Every step is a new process, so a second run is a second launch.
- **No dialog, no foreign item.** The program calls `SecKeychainSetUserInteractionAllowed(false)` before anything else, adds with `SecItemAdd` and `kSecUseKeychain`, and queries, updates and deletes with `kSecMatchSearchList` naming one keychain, so a refusal returns an error and no other keychain is searched. No item of the login keychain was read, written or listed.
- **Throwaway keychains, out of the search list.** Created by the program with `SecKeychainCreate` and a throwaway password; a keychain created that way is not added to the search list unless it is the login or the System keychain (*source*: `StorageManager.cpp`, `shouldAddToSearchList`). `security create-keychain` was not used, since it adds the keychain to the list. `security list-keychains` was the same before and after, and every keychain, the certificate, its key and the builds were deleted at the end.
- **The format of the login keychain.** securityd gives a new keychain the format with partitions, blob version `512`, only when its path contains `/Library/Keychains/` and does not start with `/Library` or `/System/Library`, as `~/Library/Keychains/login.keychain-db` does; anywhere else it gets the old version `256`, without partitions (*source*: `OSX/libsecurityd/lib/ssblob.cpp`, `getCurrentVersionForDb`). So the keychains of the test lived in `<temporary folder>/home/Library/Keychains/`, and `security dump-keychain -a` printed `version: 512` for them. The first runs, in a plain temporary folder, got `256`; they are kept in the table as a contrast.
- **The certificate.** RSA 3072, valid ten years, `basicConstraints = critical, CA:false`, `keyUsage = critical, digitalSignature`, `extendedKeyUsage = critical, codeSigning`, made with `openssl req -x509` and imported only into a second throwaway keychain. It was never trusted and never in the search list: `security find-identity -p codesigning <that keychain>` printed `CSSMERR_TP_NOT_TRUSTED` and `0 valid identities found`, which is how it would be on the Mac of anyone who installs Blossom.
- **Signing.** `codesign --keychain <path> --sign <SHA-1>` answered `no identity found`: the option only narrows the identities "on the user's search list" (*documented*: `man codesign`). The builds were signed instead with `SecCodeSignerCreate` and `SecCodeSignerAddSignatureWithErrors` of Security.framework, the calls behind `codesign`, with the identity from `SecIdentityCreateWithCertificate` on the throwaway keychain. `codesign --verify --strict` and `codesign --verify --deep --strict` then passed on every build and bundle, with the certificate untrusted.

### Results

Designated requirements, `codesign -d -r-`:

```
ad hoc, build 1:      designated => cdhash H"a0c1cc76167b1ae95d9e198f5dc6e46536752162"
ad hoc, build 2:      designated => cdhash H"954e5bc09fea8f02e7a60bc040aa724549e3e0fe"
certificate, build 1: designated => identifier "dev.blossom.study" and certificate leaf = H"09cd7d7498badf6228c48dcc32aaf0148b3e4306"
certificate, build 2: designated => identifier "dev.blossom.study" and certificate leaf = H"09cd7d7498badf6228c48dcc32aaf0148b3e4306"
```

Signed ad hoc, the requirement is the hash of the code, with `--identifier` and inside a bundle alike; with the certificate it is the same for both builds (*tested*).

| Signature | Keychain format | Build 1 keeps the item, and reads it in a new launch | Build 2 reads it |
|---|---|---|---|
| Ad hoc | `512` and `256` | Yes | No, `-25293` `errSecAuthFailed` |
| Certificate | `512`, the login keychain's | Yes | **No, `-25293`** |
| Certificate | `256`, without partitions | Yes | Yes |

Loose executables and bundles gave the same answers to reading (*tested*). The ACL of the item build 1 kept with the certificate, from `security dump-keychain -a` (paths shortened):

```
entry 0: authorizations (6): decrypt derive export_clear export_wrapped mac sign
    applications (1): …/signed/probe1 (OK)
        requirement: identifier "dev.blossom.study" and certificate leaf = H"09cd7d7498badf6228c48dcc32aaf0148b3e4306"
entry 1: authorizations (1): encrypt          applications: <null>
entry 2: authorizations (1): integrity        applications: <null>
entry 3: authorizations (1): partition_id     description: cdhash:1f3bab44154f1c610ea79dfb1c42a9ce7a1b0960
entry 4: authorizations (1): change_acl       applications (0)
```

The ACL names the certificate, which build 2 satisfies; entry 3 names build 1 by its code hash, and that is what refuses build 2.

### Why: the partition list

- In a keychain of that format each item carries a partition list, checked after the ACL. securityd sets it, when the item is made, to the partition of the process that makes it, and a process outside the list is refused unless the user approves with the keychain's password (*source*: `securityd/src/localkey.cpp`, `setOwner`; `securityd/src/acls.cpp`, `validatePartition` and `extendPartition`). Changing the list otherwise needs the keychain's password, which Blossom does not have (*source*: `acls.cpp`, `changeAcl`).
- The partition of a process is `apple:` or `apple-tool:` for Apple's code; `teamid:<team>` for code signed by the App Store, TestFlight, a Developer ID or an Apple Development certificate; `unsigned:` for unsigned code; and for any other signature "cannot positively classify this code, but it's signed", `cdhash:<hash of this build>` (*source*: `securityd/src/clientid.cpp`, `partitionIdForProcess`). Ad hoc and self-signed fall in the last case: entry 3 above is `cdhash:` (*tested*).
- So a designated requirement that stays the same is not enough. Only a team identifier issued by Apple gives a partition that survives an update, which is why a Developer ID would keep items of the file-based keychain across updates too (*supposed*: not tried).

### What a later build can do with an item it cannot read

*Tested* in the format of the login keychain, build 2 acting on an item build 1 kept:

| Operation | Ad hoc | Certificate |
|---|---|---|
| Read the secret | No, `-25293` | No, `-25293` |
| See that it exists (attributes, no data) | Yes | Yes |
| Overwrite it, `SecItemUpdate` | Yes: `encrypt` is open to any application, and the partition becomes build 2's while the ACL still names build 1, so no build reads it any more | Yes: the partition becomes build 2's, build 2 reads its own value and build 1 is refused |
| Delete it, from an app bundle | Yes | Yes |
| Delete it, from a loose executable | No, `-25244` `errSecInvalidOwnerEdit` | No, `-25244` |
| Add one with the same service and account before deleting | No, `-25299` `errSecDuplicateItem` | No, `-25299` |

- In a bundle, the whole cycle worked for both signatures: build 2 reads, `-25293`; deletes, `0`; adds the token typed again, `0`; and reads it in two later launches, `0`. Build 1 then could not read build 2's item and could delete it (*tested*).
- Another bundle, `dev.other.study`, signed ad hoc, could not read the item and could delete it; a loose executable with another identifier could do neither (*tested*). Why a bundle may delete where a loose executable may not was not found.
- One `SecItemDelete` with a service and no account removed one item of three; three calls removed them all (*tested*). TN3137 warns that the `SecItem` shim over the file-based keychain has limitations, "some limitations are just bugs".
- `kSecAttrSynchronizable` `false` and `kSecAttrAccessibleWhenUnlockedThisDeviceOnly` were accepted by `SecItemAdd` (*tested*); what the second does in the file-based keychain was not checked.
- **No dialog.** On the file-based keychain `SecItem` does not read `kSecUseAuthenticationUI` or `kSecUseAuthenticationContext` (*source*: `OSX/libsecurity_keychain/lib/SecItem.cpp`, which has neither). `SecKeychainSetUserInteractionAllowed(false)` makes the process send a null credential instead of a prompting one, for that process only (*source*: `OSX/libsecurity_keychain/lib/Globals.cpp`), and is deprecated since macOS 10.10 in the SDK. With it, every refusal above came back at once as an error code. With interaction allowed, a read refused by the partition asks for the password of the keychain, and approving adds the build to the list (*source*: `extendPartition`); not tried, since no dialog was to be raised.

### Gatekeeper and Sparkle

- **Gatekeeper treats both the same.** `spctl --assess --type execute -vvv` printed `rejected` for the bundle signed ad hoc and for the one signed with the certificate, the second with `origin=Blossom Study Signing`; `syspolicy_check distribution` printed `Notary Ticket Missing`, `Severity: Fatal`, for both (*tested*). Neither was launched with a quarantine, so the dialog itself was not seen; an app that is not notarized is allowed in Privacy and Security either way, the Control-click shortcut having gone in macOS 15 (*documented*: [runtime protection in macOS Sequoia](https://developer.apple.com/news/?id=saqachfa)).
- **Sparkle would gain a second key.** Sparkle 2.10.1 installs an update when its archive passes the EdDSA signature against the old app's key, or when the new app satisfies the designated requirement of the old app; an update that passes EdDSA is refused only if its code signature is invalid (*source*: [`SUUpdateValidator.m`](https://github.com/sparkle-project/Sparkle/blob/2.10.1/Sparkle/SUUpdateValidator.m) and [`SUCodeSigningVerifier.m`](https://github.com/sparkle-project/Sparkle/blob/2.10.1/Autoupdate/SUCodeSigningVerifier.m)). The same check with `codesign --verify -R="<requirement of build 1>"` on build 2 printed `code failed to satisfy specified code requirement(s)` ad hoc and `explicit requirement satisfied` with the certificate (*tested*). Ad hoc, EdDSA is the only way an update gets in; with the certificate, whoever holds it can sign an update Sparkle accepts without the EdDSA key, given a way to serve it through the feed (*supposed*, from the source; not tried).
- **Hardened runtime.** The designated requirement names the identifier and the leaf only (*tested*), so `--options runtime` does not enter it; signing with the flag was not completed, since the test signer could not pass it.

### Verdict

A self-signed certificate does not let a new build read a token the previous one kept: the requirement matches, the partition does not, as for ad hoc (*tested*). It adds a secret to keep, a second key that Sparkle would accept, and nothing to Gatekeeper. Expiry and rotation of the certificate were not tried, since it does not help. A keychain file of Blossom's own outside `~/Library/Keychains`, in the old format, would let the certificate work (*tested*, version `256`), but Blossom would have to unlock it with a password kept where it can read it without a dialog: in the login keychain, where the partition refuses it again, or in a file, which is option 4 below (*supposed*). Rejected too.

### The way that works: the file-based keychain, and a new paste after an update

What the user would see, the behaviour of the Keychain *tested* as above and the text of the pane *supposed*:

1. The user pastes a token. It is kept in the login keychain, and every launch of that version reads it, without a dialog.
2. Sparkle installs the next version. Its first read is refused, `-25293`. Requests go without the token and the plugin says what it misses, as today, and the pane says, instead of the kept token: "Kept by an earlier version of Blossom, which this one cannot read. Paste it again."
3. The user pastes it. Blossom deletes the old item and adds a new one, read without a dialog until the next update.
4. A Debug build changes its hash with every build, so a contributor pastes again after each one (*supposed*). Its items are apart already, service `Blossom Development plugin credential`.
5. Removing a plugin or `Blossom --uninstall` deletes the items of any version, from the bundle.

Against memory only, it asks once per update instead of once per launch, never with a dialog. What it takes, small:

- **`keychain.swift`.** Without `kSecUseDataProtectionKeychain` and the `LAContext`; `SecKeychainSetUserInteractionAllowed(false)` called once at launch, before any Keychain call. That function is deprecated and Swift warnings are errors here, so either it is called from a target that allows that one warning, or the Platform target downgrades it with `-Wwarning DeprecatedDeclaration` of Swift 6.1 and later (*supposed*: not compiled).
- **Writing** deletes and then adds, and never updates in place: an update over an item of an earlier ad hoc build leaves an item no build reads (*tested*).
- **Reading** tells apart a secret, nothing (`-25300`), an item kept by another build (`-25293`), and a locked keychain (`errSecInteractionNotAllowed`, *supposed*: not tried). `CredentialKeeper` and `CredentialStore` return that outcome, and the core decides what the pane says.
- **`deleteAll`** repeats `SecItemDelete` until `errSecItemNotFound`; `count` already reads attributes, which items of other builds still give (*tested*).
- **Migration.** None: no published build and no Debug build signed ad hoc ever kept an item in the data protection keychain. The handling of `errSecMissingEntitlement` goes with it.
- **Threats.** Any app of the user can see that the item exists and overwrite it, and any app bundle can delete it, without a dialog; reading it takes the password of the login keychain (*tested* with other builds and another bundle). An overwrite makes Blossom send a token the other app chose to the plugin's one host (*supposed*). The data protection keychain would not allow this, and cannot be had without a Developer ID.
- **Release.** Nothing to add to the workflow: no certificate and no new secret.
- The same change updates [../decisions/credentials.md](../decisions/credentials.md), [../permissions.md](../permissions.md), [../privacy.md](../privacy.md) and the checks of a token in [checks.md](checks.md).

### Options until a Developer ID

1. **Memory only.** The refresh token is kept while Blossom runs and lost when it quits; signing in again is a click when the browser is still signed in and the app already approved (*supposed*). Nothing on disk, no dialog. It works for pasted tokens too.
2. **File-based keychain, and a new paste or sign-in after each update.** Kept across launches, lost on every update, never a dialog; described above (*tested*).
3. **A self-signed certificate.** Rejected: it keeps nothing across updates in the login keychain and gives Sparkle a second key (*tested*).
4. **A file of mode `0600`.** Any process of the user reads it. Rejected.

With a Developer ID the data protection keychain becomes usable, through a provisioning profile with the keychain group, and the file-based keychain would keep items across updates through the team's partition (*supposed*: neither tried).

## Recommendation

1. **First, where tokens live.** Without it nothing below, and nothing today, keeps a token in a release. Option 2, the file-based keychain with a new paste after each update, keeps tokens across launches without a Developer ID and was tested; option 1, memory only, is the fallback. A self-signed certificate was tested and keeps nothing across updates. Relative work: small for either.
2. **Linear first.** A public client, refresh with `client_id` alone, a read-only scope that makes "Sending with its token" safe to explain, and a plugin that already exists. Core: the provider list, the code flow with PKCE, the loopback listener, refresh with rotation, revocation, the new rows of the pane, and `bearer` for the signed-in token. Medium to large, most of it shared by every provider after.
3. **GitLab.com second**: the same flow, `read_api`. Small once Linear is done; a plugin to write.
4. **GitHub third**, as a GitHub App with read permissions, the code flow with PKCE and the secret shipped as GitHub's documentation says, the device flow left off. Small in the core, plus the case of an organization that has not installed the app, and no notifications.
5. **Sentry fourth**, through the device flow, `sentry.io` regions only. Medium: the device flow is new.
6. **Vercel waits** for API permissions to leave the private beta. **Jira keeps the pasted token**, with `basic` decided apart.
7. **Discarded:** reusing the MCP servers' sign-in for the API, a plugin speaking MCP as the general way, endpoints or client identifiers declared by a plugin, custom URL schemes, an embedded web view, and tokens in a plain file.

### What only the maintainer does

For each provider taken up, from an account of the project and never one tied to a person:

| Provider | Where | With what |
|---|---|---|
| Linear | A workspace for the project, Settings, API, OAuth applications | Name Blossom, distribution public, redirect `http://127.0.0.1:<port>/callback` for each port chosen, the logo |
| GitLab | A group of the project on GitLab.com, Settings, Applications | Not confidential, scopes `read_api` and `read_user`, the same redirects |
| GitHub | The organization of the project, Developer settings, GitHub Apps | Read-only permissions the plugins need, "Expire user authorization tokens" on, callback `http://127.0.0.1/callback` (whether a GitHub App ignores its port, as an OAuth App does, is to be tried first), device flow off, no webhook; the secret goes in the build |
| Sentry | sentry.io, an organization of the project | A public application for the device flow, read scopes |

Each identifier then goes in the provider list of the core, by a commit of the maintainer.

## Decisions for the maintainer

Decided on 3 December 2026: the maintainer wants signing in, so that nobody has to create, copy and paste a token. It is not built yet: it waits for the signed build, which settles the first decision below, where a token lives. The order of the recommendation stands, Linear first.

1. **Where tokens live until a Developer ID.** Recommended: the file-based keychain, asking for the token again after each update, as "The way that works" describes; not a self-signed certificate. Settled in December 2026 by the Developer ID itself: a release is signed with the team and carries the keychain group, so it keeps tokens in the data protection keychain, as Blossom already does; see [distribution.md](distribution.md#signing-with-a-developer-id-and-notarizing). That a token survives an update waits for the first two releases.
2. **Whether a provider list compiled into the core is the contract**, rather than endpoints in a manifest. Recommended: the list, closed, as the kinds of a credential are.
3. **Whose client identifier.** Recommended: Blossom's, one app per service, registered by the project.
4. **GitHub: the secret shipped in the binary, or the device flow.** Recommended: the code flow with PKCE and the shipped secret, as GitHub documents, treated as public; the device flow off.
5. **GitHub App or OAuth App.** Recommended: a GitHub App, for read-only permissions, accepting that an organization installs it and that notifications are out.
6. **The order.** Recommended: storage, Linear, GitLab.com, GitHub, Sentry; Vercel after its beta; Jira on a pasted token.
7. **Jira over its MCP server.** Recommended: not now; revisit if Atlassian documents PKCE for 3LO.
8. **One sign-in per plugin, or one per service shared by plugins.** Recommended: per plugin and host, as tokens are today; removing a plugin revokes its own.
9. **Whether the pasted token stays next to the button.** Recommended: yes, for self-hosted services and as the fallback when a provider blocks Blossom's app.

## Not verified

1. That each service accepts a loopback redirect with the port the system chose, except a GitHub OAuth App, which documents it.
2. That GitLab.com accepts the exchange without a secret while its metadata lists no `none`.
3. That Sentry refreshes a device-flow token without a secret, or that its code flow accepts a public client.
4. That Linear's and GitLab's revocation endpoints need no secret.
5. That a token from Linear's or Atlassian's MCP sign-in is refused by their API.
6. What the MCP tools of each service answer, and how often their names change.
7. What the file-based keychain answers when the login keychain is locked, and the dialog it shows when interaction is allowed; how it behaves with a Developer ID. The rest of the Keychain was tested.
8. That registering an app is free and unreviewed on GitHub, GitLab, Linear and Sentry for a public client.
