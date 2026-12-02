# Media

The images of the [README](../../README.md) and the social preview of the repository. Every one comes from the mock adapter of this repository; none shows a real desktop.

| File | What it is |
|---|---|
| `banner.html` | The source of the banners and the social preview. The line under the name is written here and nowhere else |
| `banner.png`, `dark/banner.png`, `social.png` | `banner.html` rendered as `#light`, `#dark` and `#social`, 1280 by 640 |
| `hero.gif`, `pipeline.gif` | Recordings of the window of Blossom alone, without the pointer, running `adapters/mock` and `adapters/mock/pipeline.json`, laid over a drawn backdrop |
| `request.png`, `detail.png`, `peek.png`, `command.png`, `plugins.png`, `dark/plugins.png` | The views of the app drawn off screen from the snapshots of the real core running the mock, laid over the same backdrop |

The backdrop, a gradient with a menu bar and a notch, is drawn, not captured.

## Pending

These images were made while the catalog held back nine logos, among them those of Claude Code, Gemini CLI and GitHub Actions. They show only the agents of the mock: Aurora Code under the `jenkins` logo, Borealis with its own mark, and the initials of Nimbus CI, which has no logo. None shows a tile of the nine, so none is wrong today. They are to be made again, recording the app, the next time the README shows the adapters of real tools, whose tiles now draw their logos.

## Rendering the banners

With Google Chrome installed, from the root of the repository:

```sh
for variant in light dark social; do
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --hide-scrollbars \
    --user-data-dir="$(mktemp -d)" --window-size=1280,640 --force-device-scale-factor=1 \
    --default-background-color=00000000 --virtual-time-budget=8000 \
    --screenshot="/tmp/$variant.png" "file://$PWD/documentation/media/banner.html#$variant"
done
```

Then copy `light.png` to `banner.png`, `dark.png` to `dark/banner.png` and `social.png` to `social.png`. The page loads Outfit from Google Fonts, so it needs the network.

## Turning a screen recording into a GIF

```sh
ffmpeg -i clip.mov -filter_complex "[0:v]fps=15,scale=880:-2:flags=lanczos,format=rgb24,split[a][b];color=c=0xF0685C:s=16x16,format=rgb24[r];color=c=0xF5B544:s=16x16,format=rgb24[y];color=c=0x46C28A:s=16x16,format=rgb24[g];color=c=0xE0489E:s=16x16,format=rgb24[m];[r][y][g][m]hstack=inputs=4[sw];[a][sw]overlay=0:0:shortest=1,palettegen=max_colors=256:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" -loop 0 clip.gif
```

The four small squares only weigh the palette, so the colors of failed, needs you, done and the accent survive in a clip where they cover a few pixels; they do not appear in the GIF. Keep every GIF under 4 MB: shorten the clip before lowering the size or the frame rate.
