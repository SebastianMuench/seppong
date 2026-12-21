# Gameplay checks

Use the [gameplay map](../README.md#where-to-add-gameplay) to locate simulation, input and rendering code. Exercise changed gameplay through `World::tick` where practical. Cover effect expiry, simultaneous pickups and round completion after a minigame reward when they apply to the change.

## Timing and pickups

- Use `timers.now` or `effect_dt` for timed bonuses so they pause during minigames and scale with PartyBox slowdown. PartyBox waves and the ball's own slowdown countdown use the unscaled gameplay step (`STEP`).
- Check that simultaneous pickups apply in order and that only the first challenge starts. See [Adding a power-up](../README.md#adding-a-power-up).

## Gallery and controls

- Use `GameSettings::language` and `lang.pick(german, english)` for player-facing text. German is the default. Check pixel title glyphs in `src/draw/arcade.rs` and check for clipping in both languages on desktop and touch layouts.
- Give gallery names and descriptions separate `Localized` values in `src/power_ups/catalog.rs`. Name the collectible in the card title and describe the effect underneath. Keep brand names and translate common object names.
- Share icon animations between falling items and gallery cards through `src/draw/pickups.rs`. Use the gallery's visible range for drawing and hit testing. Verify navigation across pages and toggling a card on the last page.
- Exercise keyboard and pointer controls in portrait and landscape. Use [Gameplay previews](preview.md) to reproduce visual states and run its screenshot comparisons for HUD or gallery changes.

## Levels and El Dorado

- Add levels to both `LAYOUTS` and `PORTRAIT` in `src/levels.rs`. Check that required hits increase on each grid and that only the final clear wins the game.
- For each El Dorado island, test a winning sequence of card and tile choices through `Challenge::travel` and check that it reaches `Phase::Reveal`.
