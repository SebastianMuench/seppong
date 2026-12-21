# Seppong

The goal of the project is to get familiar with Rust, so if you
find things you think could be improved, please let me know!
I'm always open to suggestions.

As I'm only at chapter 6 of the rust book, i'll refactor the
code as I learn more about it.

As I didn't want this to be too plain I've build-in some
references of my friend group.

## Future Plans

- [ ] Aufguss minigame — Build heat with successful paddle returns. In a timed
      challenge, use a ladle and water bucket at the stove and watch the
      thermometer to keep the sauna at the ideal temperature without overheating.

- [x] implement a power up that let's the beer bottle rotate and
      'shoot' a stream that pushes balls up
- [ ] rebalance power ups (either max amount or way lower drop chance) - this will be ongoing
- [x] Nice Game Won/Lost Screens
- [x] stylized background
- [x] handling the paddle height scaling
- [x] six progressively harder levels
- [x] multi-hit bricks
- [x] add a menu
- [x] create background music
- [ ] improve bear fountain animation
- [ ] track overall game tries
- [ ] highscores
- [ ] more power ups
  - [x] cowbell (Yachter toast that knocks balls upward)
  - [x] extra life power up
  - [ ] moses (removes middle blocks and splits pool water)
  - [x] fliesentisch (wichtig! not sure what this should do yet)(klos - nimm einfach das bild)
  - [ ] bad version of items, you can hardly recgonize and if you pick it up it will joke about your mother.
  - [ ] clock item that spawns aldiman after 3 levels
  - [ ] ofen: (jumping mini game over the pieces of woot): spawn a shitlot of fireballs
  - [ ] pasi: grow a weed plantage. let's an urwald grow.
  - [ ] emma is cold everytime
  - [ ] separate verions of background games
  - [ ] badman x harry potter x rabbit x dieing tiger in the backbground
  - [ ] marian fucks over the alcohol shelf
  - [ ] marian is a bad person (as a tiger)
  - [ ] pasi as the god of forge. upgrades every item (needs to include multiple item lvls)
  - [ ] fireball x fliesentisch interaction
  - [ ] moeven and lighthouse
  - [ ] red vinni -> he's basically dieing
  - [ ] special formation easter eggs (or on hard settings instead of bricks)
  - [ ] sleeping felix as roudblock - can block downfalling balls and does nothing beside it
  - [ ] ems als zwerg
  - [ ] danny falls over
  - [ ] stockbrot
  - [ ] kapuff manager to explain items
  - [ ] erik auf e-scooter
  - [ ] raven kueth macht coolen trick und faellt ins feuer
  - [ ] sadges for hannes & guru
  - [ ] kata.b. thinks it's dirty - could clean up the background table :D
  - [ ] kata kai brings in a horse
  - [ ] freezer you need to load aup
  - [ ] sam gets scammed
  - [ ] gerda no sound (weingut jonas)
  - [ ] kniescheiben mini game -> aua
  - [ ] bierflasche in der mitte kapuut -> hitbox greift da dann nicht
  - [ ] emma katta paula wine?? wackel ball -> only visual
  - [x] Beamer (mirrored balls break bricks for 12 seconds)
  - [x] pool (rising water bounces balls back for eight seconds)
  - [x] Gabelstapler (takes 30 seconds to move one brick, which you can still hit on the forks)
  - [x] JBL PartyBox 300 (alternating bass waves briefly slow balls on contact)
  - [ ] Mo power up (music skips and cycles between louder and quieter)

## Levels

Clear all six boards to win. Silver bricks take one hit, blue bricks take
two and gold bricks take three. The dots show how many hits a reinforced
brick has left. Fireballs break any brick immediately. Power-ups drop
only when a brick breaks.

After a minigame, a quick 3–2–1 countdown gives you a moment to spot the
balls before play resumes. The whole countdown lasts one second at every game speed.
If a reward clears the board, the result appears immediately.

Tap or press Space to advance after clearing a level. On Victory or Game
Over, use Up and Down to choose between playing again and the main menu.
Press Enter or Space to confirm, or Esc to return to the menu. A retry
starts the current level after a loss and level one after a win. Each board starts
with a fresh paddle and ball. Your item frequency setting carries over.

## Language

The game starts in German. Open **Einstellungen → Sprache** and tap the row
or press Left or Right to switch to English. The change applies immediately
and lasts until you close or reload the game.

## Audio

Open **Einstellungen** or **Settings** to adjust **Musik / Music** and
**Effekte / Effects** separately. Drag or tap either slider, or select a
row with Up or Down and change it with Left or Right. The left edge mutes
that channel. Volume settings last until the game closes or reloads.

Browsers may require a tap, click or keypress inside the game before audio
starts. Both web loaders use Macroquad's audio plugin and Ogg Vorbis.
On Linux, building with audio requires the ALSA development files.

The soundtrack and event mapping live in `src/audio.rs`. Put game-ready
Ogg files in `assets/audio/`. Both the desktop and website builds use them.

## Item Overview

Tap or click a card to toggle its power-up. With a keyboard, use the arrows
to select a card and Space or Enter to toggle it. The gallery holds nine
cards per page on desktop and six on touch layouts. Use the on-screen arrows, Page Up or Page Down to switch
pages. Moving up or down across a page boundary also changes pages. Choices last until you
close or reload the game. Only enabled items drop, including during Grill.
Turning every item off stops drops. Leaving one on gives it every drop
at the usual item frequency.

## Where to add gameplay

- `src/game.rs` handles frame timing, screen transitions and drawing. Load
  textures in `src/assets.rs` and keep rendering in `src/draw/`.
- `src/screens/` handles menu, settings, gallery, pause and result controls.
  Return an `Action` for changes that need the game or window. Controllers
  accept a key predicate and pointer selections so tests can run headlessly.
- `src/input.rs` converts keyboard and pointer input into `PlayerInput`.
  Movement persists across ticks. A release is consumed by the next tick.
- `src/world.rs` owns the current round. `World::tick` runs one fixed step
  and returns a `RoundOutcome`. Movement and collision functions in
  `src/system/` take the simulation data they need.
- To test gameplay without a window, construct a `World` with a level, grid
  and settings. Call `tick` with input, the board width divided by its height,
  and settings. Stop on any outcome other than `Playing`.

## Reacting to gameplay events

`src/events.rs` defines `GameEvent`. Emit events by pushing them into
`entities.events` in simulation order. Each tick or minigame update starts
with an empty buffer. A brick hit emits either `BrickDamaged` or
`BrickDestroyed`, so counting breaks only requires matching the latter.

For reactions that affect gameplay, process events inside the simulation
before resolving the round. See `ActiveEffects::collect` for pickup ordering.
For visual or audio feedback, add a consumer alongside `Effects::on_event`
in `Game::apply_outcome`. This runs once per simulation step, including
when several steps occur in one rendered frame. Consumers share the events
and leave the buffer intact.

## Adding a power-up

1. Add an entry to the catalog in `src/power_ups/catalog.rs`. The catalog
   generates the PowerUp enum and defines gallery order, text, pickup texture,
   hitbox size and placement. Give the collectible a name and describe its
   effect separately, both in German and English. Use `centered: true` for a centered drop.
   Weight 1 is standard. Relative weights only affect which enabled item drops
   after a brick passes the frequency check.
2. Handle the new variant in `ActiveEffects::activate` in
   `src/power_ups/manager.rs`. Keep complex behavior in its own module.
   Use the level clock or gameplay delta for timed effects so pauses and
   minigames preserve their duration.
3. Static icons work automatically. Add custom animation to the shared
   pickup renderer if needed. For a board game, return a Minigame from
   activation and add its update and drawing to `src/minigames/mod.rs`.
   The first minigame collected in a frame takes priority. Normal pickups
   still apply in collection order.

### Effects that move balls

Implement `BallModifier` in the effect's module. Use `Default` for the
initial state and implement `advance` and `finished`. A second pickup restarts
the effect unless you override `refresh`, as Pool does to preserve its depth.

Add an optional field to `ActiveEffects`, call `activate_modifier` on pickup
and `advance_modifier` in `after_movement`. Pass the scaled delta for normal
bonuses. PartyBox waves use the unscaled step. Keep the order explicit so
simultaneous effects interact predictably before the game checks for lost balls.

### Minigames and rewards

Add the challenge under `src/minigames/` and register its variant, input
and drawing in `Minigame`. Return `ChallengeOutcome::Running` during play,
including interactive rewards. Send each `Reward` to `World::apply_reward`
when it takes effect. For example, the Kraken destroys bricks as it moves.

Return `Won` or `Lost` when the challenge ends. `World::resolve_minigame`
records the result and checks the board before resuming the level clock.
Test both the challenge outcome and any level completion caused by a reward.

## El Dorado

Catch the golden mask to freeze play and visit one of eight islands.
Reach the temple at the top with four cards. Match machetes to jungle,
paddles to rivers and coins to deserts. Each step costs the number on the
neighboring tile. A strength-two card covers two consecutive one-cost
steps or one two-cost step.
Playing another card discards any leftover strength. Two weaker cards
cannot pay for a single step. Running out of moves ends the trip safely.

Tap a card and a highlighted tile, or use Left/Right for cards, Up/Down
for destinations and Enter or Space to move. At the temple, tap one of
three heroes or choose with Left/Right and confirm. For Nathan's Three
Wishes, tap bricks or use the arrows and confirm each target. The level
clock stays frozen through the choices and the one-second pause. Hero
effects reset each level.

## Verräter an Bord

Catch the game box to pause the round and reveal two pirates. One is secretly
the Meuterer. Tap a portrait or select with Left/Right and confirm with Enter
or Space. It's a 50/50 guess with no time limit or penalty for a wrong pick.

Find the mutineer and the Kraken smashes the fullest row, including reinforced
bricks. Ties go to the topmost row. Loot starts falling when play resumes.
Switch the box off in Item Overview to skip these encounters.

## JBL PartyBox 300

While a bass wave slows a free ball, other timed bonuses count down at
55% speed to match its movement. Multiple slow balls share the same
slowdown. Waves and falling items keep their normal pace.

## KENNER

The cup takes over the paddle for six seconds. It chases reachable items,
tracks balls between pickups, releases sticky balls and bounces missed
balls back into play. The view clears for the last
second before control returns. Catch another cup to restart the effect.

## Beamer

Catch the bottle caps and let their violet projections pass through bricks.
Each projection deals one hit per contact, or breaks the brick immediately
with Fire Ball. Sticky Paddle hides a projection until release. Another
Beamer resets the 12-second timer. Pausing freezes the countdown.

## Pause menu

During a level, press P or Escape to pause or resume. Use Up and Down to
choose Resume, Restart Level, or Main Menu. Press Enter or Space to confirm.
Restart Level starts the current level over. Returning to the main menu ends
the run.

## Playing on a phone

Tap Play, then drag horizontally anywhere on the game canvas. In portrait
mode you can drag below the board to keep the paddle visible. Lift your
finger to release sticky balls. Tap the pause icon in the top right, then
tap a menu option. After a round, tap to continue.

Tap settings rows to cycle values or gallery cards to toggle items. Tap
Back to return to the main menu. Keyboard controls still work.

## Updating the website

Run `./scripts/sync-website.py` from the Seppong root with the website
checked out at `../website`. You need Python 3, the Rust target
`wasm32-unknown-unknown` and the website's npm dependencies.

The script builds release WASM, copies changed game files and assets, and
updates the loader and iframe cache keys from content hashes. It runs
`npm run build` in the website when files change. Website-only files stay
in place. Review both repositories before committing. The script never
commits, pushes or deploys.

Use `./scripts/sync-website.py --check` to build WASM and compare files
without writing to the website. It exits with status 1 if a sync is needed.
If browser imports change, update both loaders manually and preserve the
website's loading screen and fullscreen target. Check the built game through
the desktop 3D room and mobile Play Seppong button after syncing.

## Embedding the WebAssembly build

Build with `cargo build --target wasm32-unknown-unknown --release`.
Serve the following files together over HTTP, preserving the asset paths.

- `web/index.html` as `index.html`
- `target/wasm32-unknown-unknown/release/Seppong.wasm`
- The matching Macroquad `mq_js_bundle.js` from the website
- The entire `assets/` directory

The wrapper keeps touch gestures inside the canvas and resizes on rotation.
For a phone-sized iframe, allow room below the square board for dragging.
For example, add this after the desktop iframe styles in the parent page.

```css
@media (pointer: coarse) {
  .arcade iframe {
    width: 100vw;
    height: 76dvh;
  }

  .arcade-keys {
    display: none;
  }
}
```
