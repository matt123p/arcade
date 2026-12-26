# Pinball · design and playtest plan

## What makes a good shot?

Pat Lawlor describes [balancing interruptions with flowing returns](https://www.gamedeveloper.com/game-platforms/interview-lawlor-on-modern-pinball-market-small-team-creativity) and considering the result of a miss. Leave room between obstacles, give the shooter a full orbit and feed balls back towards the bats. A miss can still set up the next shot.

[Wax Pinball’s flipper tutorials](https://www.waxpinball.com/flipper-skill-tutorials) show how much of the game happens between shots. A resting flipper should absorb some energy. A rising one should transfer more speed near the tip. A raised one should let a player pause and aim.

[George Gomez on feedback](https://www.gaming.net/george-gomez-chief-creative-officer-at-stern-pinball-interview-series/) connects the rules with what people see and hear. Give each hit a short local flash and sound. Use a different shape, brighter lamps and an unmistakable cue for the next valuable shot. Keep the ball visible throughout.

The [Mission Pinball Framework’s mode guide](https://missionpinball.org/latest/game_logic/modes/) suggests a way to reward mastery. Give beginners immediate points for contact and experienced players a second objective that changes the stakes.

## Real and virtual table references

[Stern’s Rush rulesheet](https://www.sternpinball.com/wp-content/uploads/2022/09/Rush-Rulesheet.pdf#page=6) describes hitting qualifying targets before shooting a ramp or scoop to lock balls. High Noon uses that rhythm. Knock out the doors, then make a clean shot into the exposed vault.

[Zen Studios’ Portal Pinball](https://zenstudios.com/games/pfx3-portal-pinball/) uses portals, launch plates and a hidden playfield. Starfold changes the return angle through paired portals. On Pearl Diver, chase lamps trace a submerged ball so the player can anticipate its exit.

The fan-written [Corvette rules](https://pinball.org/rules/corvette.html) describe ramps feeding different inlanes. Players on [Tilt Forums](https://www.tiltforums.com/t/stern-godzilla-general-thread-not-a-rulesheet/7215/) discuss how a good return sets up the next shot. The five new wire ramps give the player a predictable receiving flipper. A weak shot rolls back before reaching the transfer kicker.

[Comet](https://www.pinball.org/rules/comet.html) rewards target banks with timed ramp shots. [Tommy](https://www.pinball.org/rules/tommy.html) links targets to spinner scoring. Here, hit all three standups on the striped bank or accumulate twelve spinner revolutions to light the gold arrows for fifteen seconds. Each spin scores 100. Making the marked shot pays 750 base points normally or a flat 15,000 when lit. During multiball any ball can qualify the shot and the first to finish collects it.

| Table | Gold arrow shot | How to play it |
| --- | --- | --- |
| Sunset Speedway | Pit ramp | Shoot right over the flyover and catch on the left. |
| Pearl Diver | Diving bell | Shoot up into the middle cup for a timed kick towards the upper left bat. |
| High Noon | Cannon | Strike the ball left of the vault hard enough to trip the far switch. |
| Lantern Grove | Vine ramp | Climb left of the flower and prepare the right flipper. |
| Frost Peak | Ice hammer | Get past the ice to drive the central captive ball uphill. |
| Starfold | Orbit ramp | Shoot between the portals for a left return. |
| Spellbound | Cauldron | Hit the right scoop from below. Watch for the downward kick. |
| Thunder Lab | Piston | Hit the captive ball to the right of the coil squarely. |
| Mirage | Dune ramp | Shoot up the right side past the jewels for a left return. |
| Clockwork | Bell ramp | Aim left of the clock to cross the top and descend on the right. |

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

Lengths and live seconds are averages per launch. Lengths sum the distance of all balls, including travel along ramps and tunnels. One length is 740 playfield units. Teleport jumps and relaunches are excluded. Live seconds count once even when multiple balls are active. The last four columns are totals across the 24 trials. A return reaches the lower field below y = 590 after leaving the shooter lane. A climb reaches y < 295 after a return without a fresh launch.

Shot counts include both lit and unlit completions of the gold arrow shot.

| Table | Lengths | Live seconds | Returns | Climbs | Multiball starts | Shots |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Sunset Speedway | 92.2 | 40.0 | 647 | 615 | 24 | 85 |
| Pearl Diver | 103.2 | 40.0 | 325 | 305 | 24 | 60 |
| High Noon | 67.1 | 35.7 | 132 | 90 | 20 | 34 |
| Lantern Grove | 111.2 | 40.0 | 335 | 305 | 24 | 137 |
| Frost Peak | 91.2 | 36.9 | 334 | 297 | 22 | 73 |
| Starfold | 81.1 | 37.8 | 497 | 460 | 23 | 78 |
| Spellbound | 59.6 | 35.9 | 120 | 105 | 18 | 150 |
| Thunder Lab | 78.3 | 37.4 | 333 | 311 | 22 | 36 |
| Mirage | 103.5 | 39.9 | 627 | 600 | 24 | 99 |
| Clockwork | 60.6 | 36.0 | 198 | 168 | 21 | 86 |

The automated player started multiball in 222 of 240 trials. One Speedway launch bounced between symmetrical slings for over 90 seconds. Adjusting the right sling broke the loop. All 120 final hands-off trials drained within 45 seconds. Separate tests cover cradling, collision and simultaneous drains, the vault and castle gates, shields, piercing shots, breakable ice and tunnel exits.

Run `cargo test --release --locked pinball -- --nocapture` to repeat the trials. The GPU test `cargo test --release --locked pinball_cabinet -- --ignored` renders left, right and off-axis views. The previews check geometry and visibility. A human wearing a headset should still check reach, comfort, latency and perceived scale.

![Ten playfields in selector order](PinballFields.png)
