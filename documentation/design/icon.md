# Icon and mark

## App icon

[icon.png](icon.png) is the source: 1024 by 1024 on the grid of macOS, a rounded square of 824 with its own shadow and a clear margin around it.

A single sakura petal with its notch, tilted, magenta `#C4327F` at its heart and an iridescent rim of violet and cyan, on a very pale blush ground that goes from `#FDEFF0` at the top to `#FCE0DF` at the bottom.

- The icon is the one place in Blossom with depth and color that shifts.
- It keeps these colors whatever accent the user picks.
- It is a picture, not a drawing: it is edited as an image and never redrawn by hand at small sizes. At 16 points the petal reads as a magenta drop on pink, which is enough.

`apps/macos/resources/icon.icns` is made from it, and `CFBundleIconFile` in `apps/macos/project.yml` names it. From the root of the repository:

```sh
iconset="$(mktemp -d)/icon.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
  sips -z $size $size documentation/design/icon.png --out "$iconset/icon_${size}x${size}.png"
  sips -z $((size * 2)) $((size * 2)) documentation/design/icon.png --out "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$iconset" -o apps/macos/resources/icon.icns
```

The dark, tinted and clear icons of macOS 26 need a file of Icon Composer, which Blossom does not have; until it does, macOS makes those from this one.

The About pane of settings shows the icon of the bundle at 56 points, which leaves the square at about 45.

The landing serves it as `favicon.ico` and as `branding/icon.png` and `branding/touch.png`, and draws its previews for social networks in `apps/landing/src/app/api/social`. The banner of the README and the social preview of the repository are in [../media/README.md](../media/README.md).

## Mark

[mark.svg](mark.svg) is the source.

The petal of the icon, flat, in one color: one path in a square of 100. In the app it is `MarkShape`, filled with the accent, wherever Blossom names itself inside its own interface: the first launch panel at 44 points and the settings sidebar at 18. It never appears in the ear. The landing serves it in magenta as `icon.svg`, the icon of its tab.

## Agent logos

Each agent shows its own logo in its tile, as a one-color mark. See [logos.md](logos.md).
