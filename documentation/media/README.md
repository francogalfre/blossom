# Media

The images of the [README](../../README.md) and the social preview of the repository. None shows a real desktop.

| File | What it is |
|---|---|
| `banner.html` | The source of the banner and the social preview, drawn like the social cards of the landing over its art. The lines under the name are written here and nowhere else |
| `banner.png` | `banner.html` rendered as `#banner`, 1600 by 480 at twice the scale |
| `social.png` | `banner.html` rendered as `#social`, 1280 by 640, uploaded by hand in the settings of the repository |
| `hero.gif` | The demo of the hero of the landing, recorded in Chrome while it plays by itself, with each request allowed after a pause |
| `request.png`, `peek.png` | The views of the app drawn off screen from the snapshots of the real core running the mock, laid over a drawn backdrop of a gradient with a menu bar and a notch |

## Rendering the banners

With Google Chrome installed, from the root of the repository:

```sh
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
"$chrome" --headless=new --hide-scrollbars --user-data-dir="$(mktemp -d)" \
  --window-size=1600,480 --force-device-scale-factor=2 --default-background-color=00000000 \
  --virtual-time-budget=8000 --allow-file-access-from-files \
  --screenshot=/tmp/banner.png "file://$PWD/documentation/media/banner.html#banner"
"$chrome" --headless=new --hide-scrollbars --user-data-dir="$(mktemp -d)" \
  --window-size=1280,640 --force-device-scale-factor=1 --default-background-color=00000000 \
  --virtual-time-budget=8000 --allow-file-access-from-files \
  --screenshot=/tmp/social.png "file://$PWD/documentation/media/banner.html#social"
```

Then reduce each to a palette and copy it here:

```sh
for name in banner social; do
  ffmpeg -i /tmp/$name.png -vf "split[a][b];[a]palettegen=max_colors=256:reserve_transparent=1[p];[b][p]paletteuse=dither=sierra2_4a:alpha_threshold=128" documentation/media/$name.png
done
```

The page shows `apps/landing/public/art/waiting.jpg` and loads Bricolage Grotesque and Geist, the fonts of the landing, from Google Fonts, so it needs the network.

## Recording the demo

Run `bun run landing`, open it in Chrome at 1440 by 1000 points and record the black frame of the demo from the moment the page loads, about twenty seconds, until Codex is done. Allow each request a moment after it opens, so it can be read. Make a palette of the recording, and of the colors of failed, needs you, done and the accent so they survive where they cover a few pixels, with a place kept for transparency:

```sh
ffmpeg -i clip.mov -filter_complex "[0:v]fps=15,format=rgb24[a];color=c=0xF0685C:s=16x16,format=rgb24[r];color=c=0xF5B544:s=16x16,format=rgb24[y];color=c=0x46C28A:s=16x16,format=rgb24[g];color=c=0xE0489E:s=16x16,format=rgb24[m];[r][y][g][m]hstack=inputs=4[sw];[a][sw]overlay=0:0:shortest=1,palettegen=max_colors=255:stats_mode=full:reserve_transparent=1" -update 1 palette.png
ffmpeg -i clip.mov -i palette.png -filter_complex "[0:v]fps=15[v];[v][1:v]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" -pix_fmt pal8 frames/%04d.png
```

Then write the GIF from those frames: the corners outside the frame, rounded at 22 points like `--radius-notch` of the landing, are transparent, and each frame after the first keeps only the pixels that changed, transparent elsewhere, so the GIF stays small. The encoder of ffmpeg cannot do both, because it stops skipping unchanged pixels once the palette has a transparent color. Keep every GIF under 4 MB: shorten the clip before lowering the size or the frame rate.
