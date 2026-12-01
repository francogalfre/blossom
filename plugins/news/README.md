# News

A Blossom plugin that shows the headlines of the front page of Hacker News, from its public API. It sends no credential and reads nothing on the Mac.

| Contribution | What it shows |
|---|---|
| Indicator | `News` and the top headline, cut to 32 characters; or `Needs the network`, `Unreachable`, `Unreadable`, `No stories`, `No readable headline` |
| Panel | The first five stories of the front page, each with its points, and a button to read them again |
| Command | `Refresh`, which takes one more look and opens the panel |

## What it reaches

It asks for the network, with exactly one host, `hacker-news.firebaseio.com`, the public API of Hacker News, and reads, with no header of its own but `accept: application/json`:

- `https://hacker-news.firebaseio.com/v0/topstories.json`, the numbers of the stories of the front page, in order;
- `https://hacker-news.firebaseio.com/v0/item/<number>.json` for a story. The number is read as an integer and written back as one, so nothing an answer says can change the address but that number.

Each look, when peek asks for its indicator, when its panel opens and on `Refresh`, costs three requests: the front page and two of its first five stories, those not read yet first, in their order, and else those read longest ago. Each request opens its own connection, about half a second, so three fit in the time a call gives them and six would not. So the top story is read at the first look, the panel shows the five after three looks, with `A story not read yet` until then, and the points of a story are as they were when it was last read. It remembers the stories while its module is loaded, and forgets those that left the first five. The indicator is asked about once a minute while peek is open. The API asks for no account and states no limit. Hacker News sees the address of the Mac and the user agent of Blossom, `blossom-plugin`, as for any request.

Of a story it keeps `title` and `score`, and nothing else: no address, no author, no comment. A story that is `dead` or `deleted`, has no title, or whose answer cannot be read, shows `A story that could not be read`; a job offer of the front page shows as a headline, with its points when it has them. Only the plain title, 128 characters at most, and the points of a story are kept between looks. A headline is text written by others, so it is shown in printable ASCII only, every other character a space, joined and cut to 32 characters in the indicator and 128 in the panel: a headline written to reorder, hide or break the text cannot reach the notch. Real headlines lose more than that: curly quotes, dashes and accents become spaces, `café` shows as `caf` and `Bob’s` as `Bob s`, and a headline written wholly outside ASCII cannot be read. A front page that is not a list of numbers, or is past 1 MiB, is `Unreadable`; another status than 200, or a request that fails or takes longer than its call allows, is `Unreachable`.

Until the network is turned on in the Plugins pane of settings, it reaches nothing: the indicator says `Needs the network` and the panel says to turn it on.

## Build, test and install

```sh
cargo build --package blossom-news --target wasm32-unknown-unknown --release
cargo test --package blossom-news
```

The tests load the plugin through the real host with recorded answers and never reach the network. `fixtures/top.json` and the five stories, `first.json` to `fifth.json`, were read once from the API above with `curl`, without credentials, on 1 December 2026, and laid out by the formatter of the repository. The hostile answers are written inside the tests: headlines with characters that reorder or hide text, escapes of a terminal, an emoji, a combining accent, a headline of 5 000 characters, empty and invisible headlines, stories dead and deleted, a front page broken, of strings, of negative or fractional numbers, past 1 MiB or empty, a story `null`, of the wrong shape, missing or past 1 MiB, and a server that hangs.

To install it, open the Plugins pane of settings, choose "Add plugin" and pick `target/wasm32-unknown-unknown/release/blossom_news.wasm`, then turn on its network.

## Trying it by hand

1. Add the plugin and hover the ear: the chip says `News` and `Needs the network`.
2. Turn on its network and pick `Refresh` in the command bar: its panel opens with five rows, the first two with the headlines and points of the first two stories of `news.ycombinator.com`, the rest `A story not read yet`. Press `Refresh` twice more: all five are read.
3. A minute later hover the ear: the chip shows the top headline, cut.
4. Turn the network off and pick `Refresh`: the panel says to turn it on.
