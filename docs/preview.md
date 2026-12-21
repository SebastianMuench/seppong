# Gameplay previews

Run `cargo run --features preview` from the repository root. The default scene starts frozen with five charges, the Forge and a forged PartyBox. Press **G** to choose another item in the gallery.

| Key | Action |
| --- | --- |
| G | Open the gallery from gameplay. |
| D / Shift+D | Start a fresh board with the selected gallery item falling, normal or forged. |
| A / Shift+A | Start a fresh board with the selected item collected, normal or forged. |
| F | Freeze or resume gameplay or the gallery animation. |
| N | Advance one simulation tick and freeze. |
| L | Switch between German and English. |
| R | Reload the initial scene with the same random seed. |

Use the gallery's regular navigation controls to select an item. Shift has no effect on excluded items. Cusseng Aldi needs a clothing piece, so A spawns its drop. Challenge pickups enter the regular minigame. Freeze and stepping apply to the board and gallery only.

## Reproducible scenes

Set `SEPPONG_PREVIEW` **at build time**. Cargo recompiles the preview when the value changes. Use space-separated options and the variant names from the `catalog!` block in [catalog.rs](../src/power_ups/catalog.rs). Names are case insensitive. Prefix an eligible item with `+` to forge it.

```sh
SEPPONG_PREVIEW='lang=en gallery=Forge ticks=0' cargo run --features preview
SEPPONG_PREVIEW='lang=de charges=13 drop=Forge drop=+PartyBox drop=+ExtraBall ticks=10' cargo run --features preview
SEPPONG_PREVIEW='effect=+Sauna effect=Pool ticks=45' cargo run --features preview
```

- `lang=de` or `lang=en` sets the starting language.
- `gallery=LightSwitch` selects a card. Combine it with language and timing only.
- `charges=5` sets the balance before pickups are collected.
- Repeat `effect=` to collect items in order. Repeat `drop=` for evenly spaced falling pickups. Explicit drops bypass brick selection and spend no charges.
- `ticks=0` freezes the initial frame. A positive integer advances the board at 90 ticks per second until the requested tick or a state transition. Gallery ticks set the animation time. Omit `ticks` for live playback.

For browser previews, isolate the artifact from the normal website build.

```sh
SEPPONG_PREVIEW='gallery=Forge ticks=0' cargo build --features preview --target wasm32-unknown-unknown --release --target-dir target/preview
```

Use `target/preview/wasm32-unknown-unknown/release/Seppong.wasm` as the local loader's WASM response. Ordinary desktop and website builds omit the preview module. Run `cargo test --all-features` to cover the scene parser and pickup fixtures.

## Visual regression tests

From the repository root, install Node.js 22+, the Rust WASM target and the pinned Chromium headless shell. The reference screenshots were captured on Linux.

```sh
rustup target add wasm32-unknown-unknown
npm ci --prefix scripts/visual
PLAYWRIGHT_SKIP_BROWSER_GC=1 scripts/visual/node_modules/.bin/playwright install chromium --only-shell
npm --prefix scripts/visual test
```

The runner builds two frozen scenes in `target/preview` and serves them directly to Chromium using intercepted requests. It uses `web/index.html`, the game's assets and the locked Macroquad bundle with a local declaration for the quad_net plugin. No website checkout or running server is required.

The six tests compare 12 screenshots of gameplay and the Forge gallery in German and English on desktop, portrait touch and landscape touch. To run just one layout, append `-- --project=portrait` to the test command. On failure inspect the expected, actual and diff images in `output/playwright/results/`.

For an intentional visual change, run `npm --prefix scripts/visual run update`, review the images under `scripts/visual/baselines/`, then rerun the tests. Commit the reviewed baselines alongside the UI change. To add scenes, extend `scenes` in `scripts/visual/build.js` and the test list in `preview.spec.js`.
