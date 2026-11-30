# Tokens

The values of `apps/macos/sources/presentation/theme/`. Add a token there before using a value.

## Color

### Notch surfaces

Used by everything that grows from the notch: the ear, toasts, panels, the command bar and the context menu. They do not change with the theme.

| Token | Value | Use |
|---|---|---|
| Notch | `#000000` | Every surface that touches the notch |
| Raised | white at 7% | Rows under the pointer, code blocks, secondary buttons |
| Hairline | white at 10% | The only separator and border |
| Text | `#F5F5F7` | Primary text |
| Text, secondary | `#A1A1A6` | Supporting text, counts, times |
| Text, tertiary | `#7D7D85` | Hints and footers |
| Primary fill | `#F5F5F7` | The one primary button of a surface |
| On primary | `#0E0E10` | Text on the primary button |

### State

Only in badges, chips and status icons.

| Token | Value | Meaning |
|---|---|---|
| Needs you | `#F5B544` | A request is pending |
| Failed | `#F0685C` | A session failed, or an adapter stopped |
| Done | `#46C28A` | A session completed |

A state chip uses the state color for its text and the same color at 50% for its border.

### Accent

Marks keyboard focus, the selected row and the on state of a switch. Nothing else.

| Name | Value |
|---|---|
| Bloom (default) | `#E0489E` |
| Violet | `#7C5CFF` |
| Sky | `#3B82F6` |
| Graphite | `#8E8E93` |

No accent may be amber, red or green.

### Windows

Settings is the only window. It follows the theme.

| Token | Dark | Light |
|---|---|---|
| Window | `#131315` | `#FBFBFA` |
| Sidebar | `#0C0C0E` | `#F1F1F0` |
| Container | transparent | `#FFFFFF` |
| Text | `#F5F5F7` | `#1B1B1D` |
| Text, secondary | `#A1A1A6` | `#63636A` |
| Text, tertiary | `#7D7D85` | `#6F6F76` |
| Border | white at 10% | black at 10% |
| Row separator | white at 8% | black at 7% |
| Selected item | white at 8% | black at 7% |
| Switch, off | white at 16% | black at 16% |

## Type

SF Pro, the system font, for everything. Geist Mono for code only. Numbers that change use tabular figures.

| Token | Size | Weight | Use |
|---|---|---|---|
| Window title | 17 | semibold | The title of a settings pane |
| Welcome title | 15 | semibold | First launch only |
| Title | 13 | semibold | Panel headers, toast titles |
| Live | 13 | medium | The activity text in the ear |
| Body | 12 | regular | Rows, descriptions |
| Row title | 12 | medium | Agent names in lists |
| Label | 11 | medium | Chips, group names, the `+N` count |
| Caption | 11 | regular | Secondary lines, footers, keycaps |
| Tile initials | 9 | semibold | A 20 point tile without a logo |
| Code | 11 | regular | Geist Mono |
| Code, request | 12 | regular | Geist Mono, the command in a request |

Eleven points is the floor.

## Spacing

`4 · 6 · 8 · 12 · 16`. Twelve is the inner margin of a panel. Eight separates groups. Six separates items in the ear.

## Sizes

| Token | Value |
|---|---|
| Tile | 20 |
| Tile, panel header | 28 |
| Tile, settings row | 24 |
| Tile overlap in a stack | 6 |
| Tile border in a stack | 1.5, notch color |
| Badge | 7 |
| Row | 32 |
| Row, two lines | 42 |
| Control | 28 |
| Control, request | 32 |
| Panel width | 380 |
| Command bar width | 440 |
| Toast width | 360 |
| Virtual notch | 190 × 32 |
| Settings window | 880 × 560 |
| Settings sidebar | 208 |

The first strip of every panel is as tall as the notch, whatever the notch measures.

## Radii

| Token | Value |
|---|---|
| Tile, 20 | 6 |
| Tile, 24 | 7 |
| Tile, 28 | 8 |
| Control, row | 6 |
| Chip, keycap | 5 |
| Card, code block, list container | 10 |
| Notch, ear | 10 |
| Toast | 16 |
| Panel | 18 |
| Settings window | 12 |

Radii below the notch apply to the bottom corners only. Top corners are square: they meet the edge of the screen.

## Motion

| Transition | Value |
|---|---|
| Ear grows or shrinks | spring, response 0.35, damping 0.80 |
| Content inside a shape | 150 ms fade, after the shape settles |
| Toast | spring 0.40 and 0.82 in, holds 4 s, 200 ms out |
| Peek | 150 ms hover delay, spring 0.35 and 0.85, closes 300 ms after the pointer leaves |
| Request | spring 0.40 and 0.80 |
| Command bar | spring 0.30 and 0.90 |
| Reduce Motion | every spring becomes a 100 ms cross-fade |

Shapes animate their size. They do not fade in.
