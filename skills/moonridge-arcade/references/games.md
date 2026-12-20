# Game patterns

Use the closest example for the behaviour being edited. Keep distinct rules and player expectations intact. Look up exact tuning and scoring values in the game and README.

## Life loss and recovery

The shared timing in `src/impact.rs` is 0.82 s for a normal life and 1.15 s for the last. Store the cause before removing live objects. Advance the effect in the game step, draw from its normalised progress and finish it once. `impact::highlight` gives an outward burst and a pulsing outline. Preserve the point of contact even as the character tumbles away. Avoid covering it immediately with a menu.

| Game | What explains the loss | What to check |
| --- | --- | --- |
| Nova Patrol | Hold the bolt or the robot breaching the defence line, then highlight it. | A breach ends the run even with ships left. Preserve the last score until initials or game over. |
| Acorn Ascent | Retain the acorn position and animate the rabbit away from it. | A lost life and a final fall have distinct trajectories. No double damage on overlapping hazards. |
| Puddle Dash | Use the existing timed effects for a crash on land and a splash in water. | Traffic, trains, drowning and weather hazards read correctly. Successful home and stage clear use their own timing. |
| Prism Break | Keep the last missed ball visible below the rim and leave the gutter clear of text. | Additional balls and a shield avert life loss. Return to a ready serve after a nonterminal miss. |

Test contact, mid-animation pause, resume, recovery and final score entry. Verify that holding restart or a movement key cannot skip the final animation. For games without lives, use the natural outcome, such as a finish, rescue, win or recoverable spin.

## Solitaire · src/solitaire

The four-square button or F1 leaves the table. Esc cancels dialogs. Preserve the deal, clock, drag and click semantics, double-click to foundation, hints, undo and redo, and the distinction between restart and new deal. Keep rule edits and appearance changes in the settings draft until applied. Respect the animation preference, including card backs. Let subtle table motion frame the cards without obscuring rank or suit. Draw One and Draw Three keep separate top-ten wins in `high-scores.txt`. Preserve `last-game.txt` replay compatibility. Use `play.rs`, `ui.rs`, `scores.rs` and `table.wgsl`.

## Pocket Rally · src/racing

The garage selects 1–4 humans, four toys, course, Auto gas and CPU difficulty. Hide Rivals when all four seats are human. Keep each player’s colour, marker and controls together when vehicles change. Check `BINDINGS` and `KEYS` before assigning shortcuts. Esc or P pauses during driving. From pause, G returns to the garage, R restarts and Return resumes. The four squares and Esc leave from the garage.

Draw rival driving styles once per new race or restart. Keep them stable through pause and resume. Use fixed seeds for previews and benchmarks. When tuning, measure close pairs of rivals, variation in the fastest rival across rematches and player wins with and without extra throttle on all ten tracks.

When the last human finishes, freeze the official order and scores. Use `finish.rs` for the short coast, chequered flags, podium and staggered standings. Keep the race state immutable during this sequence. Skip input should reach settled results without starting another race. Offer Next race (Return or Space), Replay race (R) and Exit to garage (Esc) once the standings settle. Show the upcoming course, wrap after the last one and preserve the garage settings. Preview `results 7 0.86` and `results 7 4.2` to check the banner and podium.

Time and progress decide the race. Pinball points award a separate star. Preserve the three-lap flow, AI finish handling, per-driver scoring and the safety of jumping over a crossing. Keep course-specific landmarks, ramps, subtle ambient detail and the tiny toy scale. Use `tracks.rs`, `scenery.rs`, `trails.rs`, `pinball.rs` and `models/animals.rs` together. Each of the ten locations has three animal trails. Link paths to actual props, keep the off-road walk clear of the asphalt, reverse visits and allow collisions only on the road. Check both directions and all CPU races when moving a landmark.

## Animated backgrounds in Nova Patrol and Prism Break

Each game starts with a random choice of ten animated backgrounds and five palettes. Change both on each new run, wave or court, excluding the current choices. B cycles only the scenery. Keep the selection through life loss and pause. Use elapsed time in `src/neon.rs` and `src/neon.wgsl` to animate scenery independently of the soundtrack. Freeze it on pause or while a scoreboard is open. Apply palettes only to scenery so the ball, shots and pickups stay recognisable. Keep previews deterministic. Avoid large pulsing circles and audio visualisers across the playfield.

## Nova Patrol · src/shooter

Space starts and fires. Support holding fire while steering with arrows or A/D and mouse drag to steer and fire. Release the mouse target on mouse-up and pause. Readability depends on distinct shot colours, breakable barricades, the pink defence line, pickups and the remaining fleet. Maintain separate wave, personal best and confirmed leaderboard state.

## Acorn Ascent · src/climb

Arrows or WASD run and climb. Space jumps, and Up or Space bounces from a mushroom. Stages vary branches, gaps, ladders and routes to the chick. Preserve the visible squirrel wind-up, release from the paw, flight and roll. Brown acorns fall through gaps and golden acorns hop. Inspect the undersides of heads and acorns throughout rotations for open meshes, face winding and depth errors. Use quiet setting-specific movement such as drifting fireflies behind the branches. Check all eight layouts and increased difficulty after cycling.

## Puddle Dash · src/crossing

One deliberate directional input or click initiates a hop. Keep the railway warning, moving platforms, three distinct home pads and readable landing zones. Make the crocodile resemble a log with a discernible head, eyes and teeth. Its back supports the frog and the head remains dangerous even with closed jaws.

Pair each weather change with an outfit, idle reaction, traffic silhouettes, current or log patterns and a mechanical difference. Existing stages use shifting currents, paired summer cars, wind, a second train, accumulating snow, ice skids and telegraphed lightning. Keep the stage hint accurate. Check that weather effects leave safe surfaces and warnings visible. See `weather.rs`, `objects.rs` and `frog.rs`. Run the crossing tests after altering lane timing.

## Sunset GT · src/gt

Choose circuit with left/right, paint with C and start with Return. Accelerate during the grid countdown, steer with arrows or WASD, drift with Space and boost with Shift. The racing HUD has Pause in the upper right. Home appears on the menu, pause and results screens. P resumes and G selects a circuit from pause or results. Keep chase camera, handling feedback, lap times, position and score distinct. Each circuit has its own board with finishing place as the secondary value.

## Prism Break · src/prism

Keep the home icon in the right panel outside the paddle area. Pointer movement and keyboard steering share control without fighting. Serve with Space or a court click. Preserve the aim guide, end-of-paddle angles, power-up indicators, chain multiplier and faster court cycles. Check high-speed corners, the last brick, simultaneous balls and the shield at the 240 Hz simulation step.

The shield stays armed until it saves a ball or a new court starts. Flicker for the earliest projected miss, including side-wall bounces, and cancel the warning on a late catch. Start the break at the point of contact and disable protection immediately. During the final three seconds of the wide paddle, animate the two extensions while keeping the hitting surface fixed. Compare `shield 1 0.50` and `shield 1 0.86` in previews.

## Comet Quarry, Ember Ferry and Cargo Cove · src/cabinets

The launcher keys are 8, 9 and C. Keep the three `Cabinet` instances independent. Each has its own music choice, score table and paused run. The footer arrows and bracket keys switch tracks and save the chosen name per game. Respect the global mute and volume. Route input to the score table before the track picker.

Comet Quarry and Ember Ferry use glowing vector outlines in play and on their launcher tiles. Use `Scene::beam` and `art::trace` for the moving shapes. Keep distant lines dimmer than the rocks, cave edges and ships.

- Comet Quarry uses thrust, inertia and wraparound. Test shooting and collisions across both seams, fragment splitting, gem pickups and the two-second spawn shield.
- Ember Ferry uses gravity, fuel, self-levelling and tilted thrust. Preserve rescued pods and destroyed sentries across life loss. Show green approach lights when a landing is safe. Test a full flight through to the next stage.
- Cargo Cove accepts two queued turns and rejects reversals. Allow a move into the cell vacated by the last barge. Keep floating crates distinct from loaded barges. Check that every crate is reachable, the spawn is clear and a crash preserves the crate count. Preserve the original coil storage keys for scores and music.

Use previews such as `quarry 1 5.5`, `ferry 1 3.53` and `cargo 1 2.82`. Leave off elapsed seconds for the start panels.
