# A plugin can read the time, without a permission

**Status:** accepted

## Context

[plugins.md](plugins.md) starts a plugin with no WASI, so it has no clock. A plugin that counts what happened today cannot tell which day today is: the usage plugin named the day of the newest log instead, and a plugin that lists releases cannot say "two days ago". The time of a file, which `list` gives, is only a guess at the time now. The core itself reads no clock, see [modes.md](modes.md); that rule is about the reducer, and a host function is infrastructure.

## Decision

The host links one more function, `now`, to every plugin, granted or not. It takes nothing and answers `{ "answered": { "seconds": 1796126400, "offsetSeconds": -10800 } }`: the seconds since 1970 in UTC, and the offset of the local time of the Mac from UTC at that moment, in seconds, with summer time counted.

- **Whole seconds.** Nothing finer: a plugin needs the day and the hour, not a timer, and a clock in seconds is no use to measure how long the host takes to do something.
- **The offset, not the name of the time zone.** The offset is enough to know the local day; the name says more about where the user is.
- **No permission.** The time is not something of the user's: it is the same on every Mac in that time zone. The offset tells a plugin roughly where on Earth the user is, which a server the plugin may reach already learns from the address the request comes from. A plugin still cannot act by itself: knowing the time gives it no way to run when nobody asked, see [asking.md](asking.md).
- **It answers like the other functions**, with `failed` when the clock of the Mac is before 1970 or the local time cannot be read.

## Consequences

- A plugin can say "today", "2 days ago" or "at 14:05", in the time of the user.
- A plugin that imports `now` does not load in an older Blossom, which does not link it. The manifest does not change.
- `sdks/harness` gives a plugin a clock that stands still, at 0 seconds and offset 0 until the test sets it with `LoadedPlugin::set_time`, so a test of a plugin never depends on the day it runs.
- The offset is read when the function is called, from the time zone of the system as the C library sees it.
- Rejected: a permission for the time, a switch that would only teach the user to grant everything.
- Rejected: WASI clocks, which come with the rest of WASI and give nanoseconds.
- Rejected: the time zone by name, and the time in milliseconds.
