# Repository guidelines

Seppong is a Rust 2024 Macroquad game for desktop and WebAssembly. Runtime asset paths are relative to the project root.

## Navigation

- **Gameplay, power-ups and minigames** — start with the [gameplay map](README.md#where-to-add-gameplay) and [power-up workflow](README.md#adding-a-power-up). Follow the [gameplay checks](docs/gameplay-checks.md) for timers, localization, gallery controls, levels and rewards.
- **Artwork and screenshots** — use the [artwork guide](docs/artwork.md) for sprite conventions, and [gameplay previews](docs/preview.md) for reproducible frames and visual tests. Include reference assets with the [approved plan template](docs/approved-plan-template.md).
- **Audio regeneration** — see the [audio generator guide](scripts/audio/README.md).
- **WASM and website** — follow [Updating the website](README.md#updating-the-website). When changing browser imports, keep both loaders compatible and preserve the website's fullscreen target. Consult `../website/AGENTS.md` for site changes.
- **Rust checks** — run the commands in [CI](.github/workflows/ci.yml) locally. Use `cargo run` for the desktop game.

## Review and commits

Work on a branch and open a pull request into `master`. Merge or publish only when requested.

Keep rendering in focused modules under `src/draw/` and expose shared entry points in `src/draw.rs`. Use conventional commits such as `fix(ball-velocity): cap rebound speed`. In PRs, include the checks run and a screenshot or recording for visual changes. Call out asset, balance and WASM changes where relevant.

## Gortex query size

Start focused `explore.task` requests with `options.max_symbols: 3`. Use `output.compact: true` for batch edit receipts. Run `change.detect` with `source.scope: "all"` and `output: {compact: true, summary_only: true}` once per logical change. Use `git status --short --untracked-files=all` to catch additions that change detection skips. For signature verification and focused queries, see [Gortex query examples](docs/gortex-queries.md). Discover community skills from the skill catalog when you need them.
