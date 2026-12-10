# Euroecosia app icon

A **sprouting plant**: a cream stem with two leaves and a bud, growing from a cream pot with a
rim, all outlined in deep green ink, on the app's green field. It is drawn in the flat palette the
app's own artwork uses (`#2F6B3F` field, `#EFE9DC` paper, `#12301C` ink).

`euroecosia.svg` is the canonical master: a full-bleed 512-unit tile with a rounded square
(`rx=112`) and no border. Windows and Linux use the tile as it is; the macOS renders sit on
Apple's grid, an 824/1024 body with a transparent margin.

## Files

- `euroecosia.svg`: canonical master (also the hicolor scalable icon).
- `euroecosia-1024.png`: 1024 px full-bleed render.
- `euroecosia-macos-512.png`: the padded macOS render (Dock, window icon; embedded by the app).
- `euroecosia.icns`: macOS bundle icon (`CFBundleIconFile`), padded frames.
- `euroecosia.ico`: Windows icon, 16–256 px, embedded in `euroecosia.exe` by
  `apps/euroecosia/build.rs`.
- `hicolor/<size>/apps/ai.storyteller.euroecosia.png` (16–512) and `hicolor/scalable/...svg`:
  Linux icon theme.

## Regenerate

Replace `euroecosia.svg`, then run `packaging/icons.sh`. It needs `resvg`, plus `iconutil` on macOS;
`cargo run -p xtask -- ico` packs the Windows icon.

## Nightly channel

The Nightly icons keep the drawing, its alpha and the macOS padding exactly as the stable renders
have them. Only the background contribution changes: from the app green to the deeper Nightly
background `#1B2E20`. There is no letter badge, crescent or other mark; the app and the Launcher
name the channel in text.

`packaging/nightly-icons.py` derives the four files from the committed stable renders (the `.ico`
frames, the `.icns` slots, the 256 px hicolor render and the padded 512 px macOS master) and
records their hashes in [`nightly-provenance.json`](nightly-provenance.json). `--check` re-derives
them and compares. The three smallest macOS slots (16, 32 and 64 px) are box-filtered from the
padded master; every other frame is the same size as the stable frame it comes from, so nothing is
upscaled. The stable files are not modified.
