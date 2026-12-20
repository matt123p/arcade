# Integration and verification

## Wire a game into the shell

- Start with a nearby game module. For a fixed-screen game, `src/climb/mod.rs` shows the separation of input, simulation, audio cues, rendering, score storage and isolated preview. Keep deterministic rules in `game.rs` or `race.rs`, with visual effects consuming simulation state. Keep all games in the existing window.
- In `src/main.rs`, follow a sibling through the module declaration, `Screen`, theme mapping, game ownership, startup, `Arcade::GAMES`, switch, title, pointer, mouse, keys, cursor feedback, focus loss, tick, render, saves, direct launch flag and preview dispatch. Returning home goes through `Arcade::switch`. Preserve the game instance and call its show path on re-entry. Only the selected game advances.
- In `src/launcher.rs`, coordinate tile centres, hit boxes, keyboard selection, numbers, accent colours, title, artwork, selected border and animated attract scene. Keep existing shortcuts stable. The current ten tiles use two rows of five. Use `tile` for drawing and hit testing. Keep up/down selection aligned with the column count and reserve 0 for music. Reflow all affected artwork and hit targets when adding a tile. Check the first and last edges and the music controls. Keep animated previews independent of live runs.
- Use logical coordinates consistently after the shell maps window input. Derive drawing and hit areas from the same values. Check hover, down, release, drag away and cursor reset on screen changes. For a keyboard action, decide whether it is a single press or held input that must receive key-up. On focus loss clear controls, pause and prevent elapsed wall time from advancing gameplay after return.

## Render and animate

Use `Canvas::new(1200, 800, 2)` for crisp vector HUD art and `Scene` for dynamic geometry. Use the bundled fonts, Libre Baskerville for the collection’s serif titles and DM Sans for labels and controls. Keep control contrast reliable over the brightest background. Prefer masks and explicit layer order for scenery, action, particles, HUD and modal panels. Check actor silhouettes over both light and dark areas. Confirm correct face winding and depth through entire rotations and jumps.

Cache static artwork and HUD snapshots. Shared GPU textures can contain another game’s artwork, so invalidate them on show, level or theme changes. Invalidate the overlay on hover, score, phase, hint, sound or board changes. Use the simulation clock for gameplay animation and a separate presentation clock for launcher or menu ambience. Keep subtle motion away from text and collision cues. Avoid repainting full-resolution backgrounds every frame. Request redraw while animation is visible.

The shell clamps frame time to 0.25 s. Most action games consume an accumulator at 120 Hz and Prism Break uses 240 Hz. Preserve each game’s step and simulate the same inputs in previews. Test a slow frame and check that an event is consumed once even when a tick spans several steps. Keep input and scoring independent of rendering speed.

## Sound and music

Route each game’s effects through its own M and FX toggle. Queue one-shot events in the simulation and drain them in the wrapper, including when muted or audio is unavailable. Stop continuous engine sound on exit and pause. Match cues to visible actions such as launch, pickup, collision, loss and clear.

Use the shared stereo music stream. Register Ogg Vorbis clips from `assets/music/` in the `soundtrack!` mapping in `src/music/mod.rs`. Match one-shot cues and loops to the game phases in `docs/music.md`. Keep recording credits in `CREDITS.md` and check the launcher’s About screen when updating them. Keep the shell’s crossfade, one-third paused volume, silence out of focus and global music settings in `music.txt`. The launcher and game shortcuts control the same music settings independently of effects.

## Scores, initials and storage

1. Use a distinct stable filename and `Board::load` for a persistent points table. Use `Board::default()` for tests and previews. Existing tables are nova-scores, acorn-scores, puddle-scores, prism-scores, quarry-scores, ferry-scores, coil-scores, gt-coral, gt-alpine and gt-quay, each with the `.txt` extension. Nova also stores `nova-best.txt`.
2. On the transition into Over or Result, call `Board::finish(points, stage)` once. The second argument can be the wave or place. Use the matching column label in `Board::draw`. The board accepts positive top-ten scores in descending order and preserves earlier ties. Do not record abandoned runs or award again on redraw.
3. Pause before `Board::open`. While visible, route clicks and pointer affordances to the board and send key-down events to `Board::key` with both physical code and logical key. Keep simulation controls inactive. Draw the board last and honour its dirty state. Close back to the prior paused or completed state.
4. The editor has three A–Z letters. Type logical letters, choose a position with left/right, cycle with up/down or click the arrows. Return confirms once, highlights the saved row and opens the table. Esc skips entry or closes the table. Only confirmation creates a pending save.
5. Use `src/storage.rs` for the Moonridge data directory and temporary-file replacement. Persist pending changes through the shell’s normal update and exit paths. Preserve old saves and handle missing or malformed data. Test empty, full, tied, skipped, confirmed and reloaded tables with isolated data.

## Checks and previews

Run the relevant game tests while editing. For shared changes run the full suite and inspect rendered frames. From the checkout root use these commands as appropriate.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored
cargo build --release --locked
target/release/moonridge --preview target/home.png launcher
target/release/moonridge --preview target/throw.png ascent 1 1.12
target/release/moonridge --preview target/beach.png race 7 1.3
target/release/moonridge --preview target/entry.png initials
target/release/moonridge --preview target/blackhole.png battle 5 3.35
target/release/moonridge --preview target/disco.png breakout 8 3.5
git diff --check
```

The ignored rendering tests and offscreen previews require a graphics adapter. Inspect the saved image, including HUD edges, visual alignment with hit areas, text clipping, occlusion and the action being tested. Compare wind-up, release and recovery frames for timed events. Verify clicks and keyboard behaviour separately. See the README preview section for other scenes and time arguments. Unknown scene names fall through to Solitaire, so check that the intended game rendered.

For a requested local Mac app build, run `./package-macos.sh` followed by `codesign --verify --strict --verbose=2 'Moonridge Arcade.app'`. The bundle is ad-hoc signed for local use. Smoke-test its executable with the same preview arguments. Keep generated builds and scratch previews out of source control.
