# A plugin can read the time, without a permission

**Status:** accepted

## Context

[plugins.md](plugins.md) starts a plugin with no WASI, so it has no clock. A plugin that counts what happened today cannot tell which day today is: the usage plugin named the day of the newest log instead, and a plugin that lists releases cannot say "two days ago". The time of a file, which `list` gives, is only a guess at the time now. The core itself reads no clock, see [modes.md](modes.md); that rule is about the reducer, and a host function is infrastructure.

## Decision

The host links one more function, `now`, to every plugin, granted or not. It takes nothing and answers `{ "answered": { "seconds": 1796126400, "offsetSeconds": -10800 } }`: the seconds since 1970 in UTC, and the offset of the local time of the Mac from UTC at that moment, in seconds, with summer time counted.

- **Whole seconds, the same for the whole call.** Nothing finer: a plugin needs the day and the hour, not a timer. The host reads the clock once when it starts a call to an export, and every `now` in that call tells that moment. A clock that moved within a call, even by seconds, would let a plugin wait for the second to change, ask the host something and count its own loops until the next change, and so time a `read` that answers `not_allowed` for a missing file against one that answers it for a link out of the grant, which [permissions.md](permissions.md) says a plugin cannot tell apart.
- **The offset, not the name of the time zone.** The offset is enough to know the local day; the name says more about where the user is.
- **No permission.** The time is not something of the user's: it is the same on every Mac in that time zone. The offset tells a plugin roughly where on Earth the user is, which a server the plugin may reach already learns from the address the request comes from. A plugin still cannot act by itself: knowing the time gives it no way to run when nobody asked, see [asking.md](asking.md).
- **It answers like the other functions**, with `failed` when the clock of the Mac is before 1970 or the local time cannot be read.

## Consequences

- A plugin can say "today", "2 days ago" or "at 14:05", in the time of the user.
- A plugin that imports `now` does not load in an older Blossom, which does not link it. The manifest does not change.
- `sdks/harness` gives a plugin a clock that stands still, at 0 seconds and offset 0 until the test sets it with `LoadedPlugin::set_time`, so a test of a plugin never depends on the day it runs.
- The offset is read when a call starts, from the time zone of the system as the C library sees it, and it is the offset of that moment. A plugin that works out the local midnight from it is an hour off on the two days a year summer time starts or ends, as `plugins/usage` is.
- A plugin learns things it did not know: the offset says roughly where the user is even behind a VPN that hides it from a server; a plugin with the network can compare the time with that of its server and learn how far the clock of the Mac is off, a small mark of the machine; and a plugin can change what it does after a date, so it looks harmless while it is checked. None of these reach a file or a host the user did not grant, and the last was already possible with the times `list` gives.
- Rejected: a permission for the time, a switch that would only teach the user to grant everything.
- Rejected: WASI clocks, which come with the rest of WASI and give nanoseconds.
- Rejected: the time zone by name, and the time in milliseconds.
