# Pinball · design and playtest plan

## What makes a good shot?

Pat Lawlor describes [balancing interruptions with flowing returns](https://www.gamedeveloper.com/game-platforms/interview-lawlor-on-modern-pinball-market-small-team-creativity) and considering the result of a miss. Leave room between obstacles, give the shooter a full orbit and feed balls back towards the bats. A miss can still set up the next shot.

[Wax Pinball’s flipper tutorials](https://www.waxpinball.com/flipper-skill-tutorials) show how much of the game happens between shots. A resting flipper should absorb some energy. A rising one should transfer more speed near the tip. A raised one should let a player pause and aim.

[George Gomez on feedback](https://www.gaming.net/george-gomez-chief-creative-officer-at-stern-pinball-interview-series/) connects the rules with what people see and hear. Give each hit a short local flash and sound. Use a different shape, brighter lamps and an unmistakable cue for the next valuable shot. Keep the ball visible throughout.

The [Mission Pinball Framework’s mode guide](https://missionpinball.org/latest/game_logic/modes/) suggests a way to reward mastery. Give beginners immediate points for contact and experienced players a second objective that changes the stakes.

## Real and virtual table references

[Stern’s Rush rulesheet](https://www.sternpinball.com/wp-content/uploads/2022/09/Rush-Rulesheet.pdf#page=6) describes hitting qualifying targets before shooting a ramp or scoop to lock balls. High Noon uses that rhythm. Knock out the doors, then make a clean shot into the exposed vault.

[Zen Studios’ Portal Pinball](https://zenstudios.com/games/pfx3-portal-pinball/) uses portals, launch plates and a hidden playfield. Starfold changes the return angle through paired portals. On Pearl Diver, chase lamps trace a submerged ball so the player can anticipate its exit.

## Feature set

* Select one of ten illustrated tables before launching. Keep scores per table so a generous table cannot dominate the others.
* Play three balls with a spring launch, a short early ball save, slingshots, rubber rails and independent flippers. An upper flipper follows its own side. Let a player hold a ball, change hands and aim again.
* Light the marked targets to start a bonus round. Chain hits for a multiplier. Give clear feedback when a ball drains or is saved.
* Build the table in shared playfield coordinates. In seated VR put the near apron within reach, the far end uphill and the scoreboard above the cabinet. Both eyes see the same simulation, with real perspective and height on the ball, bats and obstacles. Keep the camera still during hits.
* Support keyboard, controller and touch. Use both hands independently in VR. Pause on focus loss. Keep sound effects optional.

## The lineup

| Table | How to start multiball | What changes the shot |
| --- | --- | --- |
| Sunset Speedway | Enter the striped flyover twice | A raised crossover carries the ball above the field into the outer orbit. |
| Pearl Diver | Shoot both shell entrances | Two tunnels cross underneath the reef. An upper left flipper can catch the return. |
| High Noon | Drop both doors, then hit the vault | The vault kicks the ball sideways towards the upper right flipper. |
| Lantern Grove | Strike the turning flower twice | Twin upper flippers feed three rotating blades. A shield catches one drain within nine seconds. |
| Frost Peak | Break all four blocks | Each hit removes part of the ice wall, opening new angles into the summit. |
| Starfold | Warp twice | Orbiting satellites deflect shots into the twin portals. |
| Spellbound | Collect both keys, then shoot through the opening doors | A secret passage sends the ball to the roof. Bumper hits briefly reverse gravity. |
| Thunder Lab | Feed the coil twice | Magnetic pulses curve shots into the core, which holds the ball briefly and fires it up the centre. |
| Mirage | Collect three moving gems | Drifting bumpers change approach angles. A nine-second shield can save one drain. |
| Clockwork | Strike the moving hands three times | The hands turn in opposite directions. Bumper hits slow the balls while the flippers stay quick. |

**Three-ball multiball.** Complete the mission or shoot the lit jackpot lane during triple scoring. Two more balls enter play and collide independently. Only the last drain costs a life. Each of the three regular balls can split once. Further completions pay 2,000 extra points. The three lamps between the slings show how many balls remain.

**Star posts.** Hit both small stars for seven seconds of ball save. Starfold and Thunder Lab give Fireball instead. The balls blaze through bumper rings and score an extra 1,000 points on entry.

![Three balls and a lit shield on Lantern Grove in VR](PinballMultiball.png)

## Acceptance checks

Play all ten using real launch and flipper inputs at varied timings. Record distance in playfield lengths, upper-field visits, contacts and returns. Probe missed shots, drains, long idle balls, flipper holds and extra bats. Tune any table that repeatedly traps the ball, feeds straight down the centre or fails to send it back uphill. Check the selector, play, pause, scores and game over. Compare both eye views and an off-axis view. Record what still needs human headset testing.

## Playtest results

The Windows release tests used 24 launches on each table at different points in the plunger cycle. A software player read the ball position and pressed the same two flipper controls as a player, with eight timing offsets. Physics ran at 240 Hz and decisions at 60 Hz. Each trial ended at the first unsaved drain or 40 seconds. These figures describe the test player, not expected human scores.

Lengths and live seconds are averages per launch. Lengths sum the distance of all balls, including travel along ramps and tunnels. One length is 740 playfield units. Teleport jumps and relaunches are excluded. Live seconds count once even when multiple balls are active. The last three columns are totals across the 24 trials. A return reaches the lower field below y = 590 after leaving the shooter lane. A climb reaches y < 295 after a return without a fresh launch.

| Table | Lengths | Live seconds | Returns | Climbs | Multiball starts |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sunset Speedway | 92.6 | 40.0 | 612 | 584 | 24 |
| Pearl Diver | 96.6 | 38.7 | 305 | 276 | 23 |
| High Noon | 80.9 | 38.2 | 179 | 143 | 22 |
| Lantern Grove | 115.1 | 38.5 | 198 | 180 | 23 |
| Frost Peak | 107.3 | 39.9 | 384 | 353 | 24 |
| Starfold | 85.7 | 38.8 | 448 | 416 | 24 |
| Spellbound | 69.1 | 34.4 | 101 | 85 | 18 |
| Thunder Lab | 75.3 | 34.5 | 342 | 314 | 20 |
| Mirage | 111.6 | 39.9 | 644 | 613 | 24 |
| Clockwork | 62.1 | 38.5 | 138 | 113 | 23 |

The automated player started multiball in 225 of 240 trials. One Speedway launch bounced between symmetrical slings for over 90 seconds. Adjusting the right sling broke the loop. All 120 final hands-off trials drained within 45 seconds. Separate tests cover cradling, collision and simultaneous drains, the vault and castle gates, shields, piercing shots, breakable ice and tunnel exits.

Run `cargo test --release --locked pinball -- --nocapture` to repeat the trials. The GPU test `cargo test --release --locked pinball_cabinet -- --ignored` renders left, right and off-axis views. The previews check geometry and visibility. A human wearing a headset should still check reach, comfort, latency and perceived scale.

![Ten playfields in selector order](PinballFields.png)
