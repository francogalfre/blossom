# A plugin declares settings, and a setting never widens what it may reach

**Status:** accepted

## Context

A plugin could not be configured: `plugins/releases` watched three repositories fixed in its code. The user needs to tell a plugin what to look at without a new module, and a value the user types is text that flows into a plugin, which may build an address or a path from it.

## Decision

- **The manifest declares its settings**, eight at most: `{ "settings": [{ "key": "repositories", "title": "Repositories", "help": "Up to three owner/name on GitHub", "default": "anthropics/claude-code" }] }`. A key is a lowercase letter and then lowercase letters, digits and hyphens, 32 at most, never twice; a title and a help are one plain line; a default is one plain line of 256 characters at most, or empty. A manifest that breaks any of it is refused whole.
- **One kind: a line of text.** A choice among declared options is not built; a plugin that needs one reads a word and says when it does not know it.
- **The core keeps the value.** The Plugins pane draws a field per setting, with the default as its placeholder and the help under it, and sends the value when the user presses return or leaves the field. The core keeps it only for a declared key and only when it is 256 characters at most with no control character, no character that hides or reorders text and no separator of lines or paragraphs; otherwise it changes nothing and the pane says it was not saved. An empty value means the default. Values are stored under `settings` of the plugin in the configuration file, as a list of `{ "key", "value" }`, and a value read from the file that breaks the rule is dropped.
- **The plugin reads them with a function of the host, `settings`, without a permission.** It answers every declared key with the value the user kept or the default. The values travel with every question as part of what the plugin has, so a change reaches the next call, loads the module again and makes its indicator stale.
- **A setting never widens what a plugin may reach.** A value is only text for the plugin: every address it builds still goes through the check of the hosts granted, and every path through the check of the paths and the folders granted. A plugin that puts a value into an address keeps the host fixed in its code and checks the value for the shape it expects, as `plugins/releases` does with `owner/name` inside `https://api.github.com/repos/<owner>/<name>/releases/latest`: an owner of letters, digits and hyphens, a name of letters, digits, `-`, `_` and `.`, never `.` or `..`, so a value cannot turn into another path, a query, a fragment or another host.

## Consequences

- `plugins/releases` reads the repositories of its setting, three at most.
- A setting is not a secret: it is stored in the configuration file in plain text and shown in the pane. Credentials are a separate decision. A plugin with the network can send what the user types to its hosts, and the pane says so under its settings, as it does for files.
- A change loads the module again, so the plugin forgets what it remembered: `plugins/releases` reads GitHub again after one. Keeping the module and changing the values in place would spare that, and is left for when a plugin needs it.
- A value the user types reaches the plugin as typed within the rule, and the plugin must still pass whatever it shows through `text::line`, since the host refuses an answer that is not plain.
- Rejected: settings that change the manifest, such as a host typed by the user, which would turn a value into a grant.
- Rejected: a choice kind now, which no plugin needs yet.
- Rejected: cutting or cleaning a value to fit, which could save something the user did not type.
