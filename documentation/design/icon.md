# Icon and mark

## App icon

[icon.svg](icon.svg) is the source.

A soft cherry blossom on a warm pink rounded square. Five rounded petals, each with a gentle dimple instead of a notch, pale at the heart and pink at the tips, around a blurred blush center. One petal points down.

- The ground is a radial gradient from `#FFC2E8` at the top through `#F488CB` to `#E05CB0`, with a faint gloss over the upper half.
- The flower sits on a blurred white glow and casts one soft shadow as a whole. Petals do not shadow each other.
- The icon is the one place in Blossom with depth and glow.
- It keeps these colors whatever accent the user picks.

Below 32 points, drop the glow and the shadow. At 16, the petals are plain white.

The icon is not in the app bundle yet. Producing the asset catalog from this source belongs to the distribution phase.

## Mark

[mark.svg](mark.svg) is the source.

The same flower, flat, in one color: the accent. It appears wherever Blossom names itself inside its own interface: the first launch panel at 44 points and the settings sidebar at 18. It never appears in the ear.

## Agent logos

Each agent shows its own logo in its tile, as a one-color mark. See the tile in [components.md](components.md). A logo identifies someone else's product; Blossom never alters its shape and never uses it for anything but that agent's tile.
