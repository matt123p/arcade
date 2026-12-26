# Pinball · design and playtest plan

## What makes a good shot?

Pat Lawlor describes [balancing interruptions with flowing returns](https://www.gamedeveloper.com/game-platforms/interview-lawlor-on-modern-pinball-market-small-team-creativity) and considering the result of a miss. Leave room between obstacles, give the shooter a full orbit and feed balls back towards the bats. A miss can still set up the next shot.

[Wax Pinball’s flipper tutorials](https://www.waxpinball.com/flipper-skill-tutorials) show how much of the game happens between shots. A resting flipper should absorb some energy. A rising one should transfer more speed near the tip. A raised one should let a player pause and aim.

[George Gomez on feedback](https://www.gaming.net/george-gomez-chief-creative-officer-at-stern-pinball-interview-series/) connects the rules with what people see and hear. Give each hit a short local flash and sound. Use a different shape, brighter lamps and an unmistakable cue for the next valuable shot. Keep the ball visible throughout.

The [Mission Pinball Framework’s mode guide](https://missionpinball.org/latest/game_logic/modes/) suggests a way to reward mastery. Give beginners immediate points for contact and experienced players a second objective that changes the stakes.

## Launching and aiming

Hold Space and watch the bar in the shooter lane. Release at the green mark (0.6 seconds) for a soft launch, or hold for a full second for maximum power. The bar stays full until you release.

Taps shorter than 0.1 seconds leave the ball in place. If a weak shot rolls back, you can try again with the same ball. Saved balls keep their progress and wait for another pull. A free retry does not renew the four-second launch save.

![High Noon plunger at 0.3 seconds, 0.7 seconds and full power](PinballPlunger.png)

[Pinball Station’s aiming guide](https://pinballstation.pl/en/how-to-play-pinball/) describes how contact nearer the tip sends a ball farther across the table. Try cradling a slow return on the left flipper on Sunset Speedway. The ball rolls over the hinge. The first quarter of the flipper adds no power, then lift and steering build gradually. Lower the flipper and let the ball roll to the middle before flipping for a shot up the left side. Wait until the ball is near the tip to reach the pit ramp on the right. The right flipper mirrors this action.

## Rolling and spin

The playfield slopes towards the flippers at **6.5°**, the pitch recommended in [Stern’s AC/DC setup instructions](https://www.sternpinball.com/wp-content/uploads/2019/06/ACDC_Luci_web.pdf#page=5). The simulation uses a **27 mm, 80.6 g steel ball** based on the [Marco Specialties PB116](https://www.marcospecialties.com/pinball-parts/PB116). The VR cabinet uses the same slope and scale.

A plunger strike starts the ball sliding. Friction at the bottom of the ball turns some of its speed into spin. After a rebound the ball can still be spinning in its old direction. The same friction can slow it down, speed it up or bend its path as it settles back into a roll.

The simulation tracks angular velocity about all three axes. For a [solid sphere rolling without slipping](https://www.phys.hawaii.edu/~morse/P170Af13-25.pdf#page=20), the ideal downhill acceleration is 5/7 of the component of gravity along the slope. At 6.5° that works out to about 0.79 m/s². Rolling resistance brings it down to about 0.78 m/s² here.

Rubber on the flippers, bumpers, slingshots and posts grips the moving surface of the ball. Incoming sidespin can change a shot even when the ball hits the same point on the flipper. Metal rails have less grip. The [Visual Pinball physics notes](https://github.com/vpinball/vpinball/blob/master/docs/PhysicsPM5.txt) describe these effects.

Clip the side of a round bumper and its rubber can put sidespin on the ball. That spin can change the angle of the next rebound. Even if you clip a bumper with a fast shot from the flipper tip, the game limits the total rebound speed after the rubber sets the angle. The same limit applies to slingshots and other powered contacts. The rubber still grips during the brief pause between powered kicks. A straight hit with no sidespin slows the incoming roll without sending the ball sideways.

The friction coefficients, spin decay and powered kicks are gameplay settings. The ball stays on the playfield plane during free motion. Wire ramps guide it along a prescribed path and set it rolling on exit. Flippers keep their middle and cross-table aiming directions, with rubber grip modifying the shot.

## Real and virtual table references

[Sega’s Frankenstein playfield overview](https://online.gameex.com/media/pinballx/all/addmedia/mary%20shelley%27s%20frankenstein%20%28sega%201995%29/English%20Manual%20%28pages%201-66%20which%20excludes%20schematics%2C%20OCR%20searchable%29.pdf#page=10) shows separate return lanes and outlanes on each side. [Pinball News’ review of Stern’s Transformers](https://www.pinballnews.com/games/transformers/index6a.html) shows how the position of the rubber post above the outlane changes the size of the opening.

On Sunset Speedway, High Noon, Spellbound and Thunder Lab, watch where the ball goes as it passes the round post above the red arrows. The inner lanes marked with green dots feed the flippers. The pit ramp on Sunset Speedway drops into the left inner lane. The outer lanes marked **OUT** carry the ball behind the flippers into the drain. An active ball save still applies.

![Five frames from a single High Noon launch. The ball passes left of the divider, rolls down the red arrows and goes behind the left flipper.](PinballOutlane.png)

[Stern’s Rush rulesheet](https://www.sternpinball.com/wp-content/uploads/2022/09/Rush-Rulesheet.pdf#page=6) describes hitting qualifying targets before shooting a ramp or scoop to lock balls. High Noon uses that rhythm. Knock out the doors, then make a clean shot into the exposed vault.

[Zen Studios’ Portal Pinball](https://zenstudios.com/games/pfx3-portal-pinball/) uses portals, launch plates and a hidden playfield. Starfold changes the return angle through paired portals.

The fan-written [Corvette rules](https://pinball.org/rules/corvette.html) describe ramps feeding different inlanes. Players on [Tilt Forums](https://www.tiltforums.com/t/stern-godzilla-general-thread-not-a-rulesheet/7215/) discuss how a good return sets up the next shot. The five wire ramps give the player a predictable receiving flipper. A weak shot rolls back before reaching the transfer kicker.

[Comet](https://www.pinball.org/rules/comet.html) rewards target banks with timed ramp shots. [Tommy](https://www.pinball.org/rules/tommy.html) links targets to spinner scoring. Here, hit all three standups on the striped bank or accumulate twelve spinner revolutions to light the gold arrows for fifteen seconds. Each spin scores 100. Making the marked shot pays 750 base points normally or a flat 15,000 when lit. During multiball any ball can qualify the shot and the first to finish collects it.

| Table | Gold arrow shot | How to play it |
| --- | --- | --- |
| Sunset Speedway | Pit ramp | Shoot up the right ramp and catch on the left. |
| Pearl Diver | Diving bell | Shoot up into the middle cup for a timed kick towards the upper left bat. |
| High Noon | Cannon | Strike the ball left of the vault hard enough to trip the far switch. |
| Lantern Grove | Vine ramp | Climb left of the flower and prepare the right flipper. |
| Frost Peak | Ice hammer | Get past the ice to drive the central captive ball uphill. |
| Starfold | Orbit ramp | Shoot between the portals for a left return. |
| Spellbound | Cauldron | Hit the right scoop from below. Watch for the downward kick. |
| Thunder Lab | Piston | Hit the captive ball to the right of the lightning bolt squarely. |
| Mirage | Dune ramp | Shoot up the right side past the palms for a left return. |
| Clockwork | Bell ramp | Aim left of the clock to cross the top and descend on the right. |

## Feature set

* Select one of ten illustrated tables before launching. Keep scores per table so a generous table cannot dominate the others.
* Play three balls with a spring launch, a short early ball save, slingshots, rubber rails and independent flippers. Pearl Diver’s upper flipper follows the left control. Let a player hold a ball, change hands and aim again.
* Light the marked targets to start a bonus round. Chain hits for a multiplier. Give clear feedback when a ball drains or is saved.
* Build the table in shared playfield coordinates. In seated VR put the near apron within reach, the far end uphill and the scoreboard above the cabinet. Both eyes see the same simulation, with real perspective and height on the ball, bats and obstacles. Keep the camera still during hits.
* Support keyboard, controller and touch. Use both hands independently in VR. Pause on focus loss. Keep sound effects optional.

## The lineup

The table selector names each special feature. The apron below the flippers explains how it works. Raised bumpers, walls and flippers cast shadows on the printed scene. Lit arrows mark shots and the star at the top marks the jackpot lane.

| Table | Special feature | How to play |
| --- | --- | --- |
| Sunset Speedway | Three-ball multiball | Finish two pit ramp runs or shoot the lit star lane. Keep at least one ball in play. |
| Pearl Diver | Third flipper | Use the left control to catch the diving bell’s return with the upper flipper. |
| High Noon | Saloon vault | Knock down both doors, then shoot the vault for 2,500 base points. |
| Lantern Grove | Spinning flower | Time a shot between the petals or strike them twice for 2,000 extra points. |
| Frost Peak | Breakable ice | Break the four blocks to open up the centre and collect 2,000 extra points. |
| Starfold | Twin portals | Enter one portal to come out of the other. Your approach changes the exit angle. |
| Spellbound | Reverse gravity | Each bumper hit can pull the ball uphill for 0.62 seconds. Watch the arrows climb the castle steps. |
| Thunder Lab | Magnetic pulse | Follow the arrows to see when the field pulls the ball towards the middle or pushes it out. |
| Mirage | Drifting bumpers | Aim ahead of the moving bumpers and watch for the turn. |
| Clockwork | Slow motion | Hit a bumper to slow the ball for 1.25 seconds. The flippers stay fast and the clock lights count down. |

On **Sunset Speedway**, two extra balls enter play once per regular ball. Further completions pay 2,000 extra points. The three lamps between the slings show how many balls remain. Only the last drain costs a life.

On every table, hit both small star posts for seven seconds of ball save. The lit jackpot lane pays 10,000 points on every table.

## VR backbox

The upright cabinet above the playfield holds a backlit illustration and a separate speaker panel. The amber display between the grilles shows your score, the ball in play, how many bumpers are lit and the current mode. It stays upright while the playfield slopes towards you.

Stern’s [KISS Pro](https://www.sternpinball.com/wp-content/uploads/2018/11/KISSPROflyer65.pdf#page=1) and [Foo Fighters Premium](https://www.sternpinball.com/wp-content/uploads/2023/11/FOO-PREM-New-Address-compressed.pdf#page=1) photos show two versions of this layout. Each of the ten cabinets here uses its own playfield illustration in full colour, with matching speaker trim.

![The ten illustrated backglasses with live scores between the speakers](PinballBackboxes.png)

![Three balls on Sunset Speedway in the VR cabinet](PinballMultiball.png)

## Acceptance checks

Play all ten using real launch and flipper inputs at varied timings. Record distance in playfield lengths, upper-field visits, contacts and returns. Probe missed shots, drains, long idle balls, flipper holds and extra bats. Tune any table that repeatedly traps the ball, feeds straight down the centre or fails to send it back uphill. Check the selector, play, pause, scores and game over. Compare both eye views and an off-axis view. Record what still needs human headset testing.

## Playtest results

Physics checks cover uphill and downhill acceleration, the transition from skidding to rolling, how rubber affects spin, the effect of sidespin on a powered shot and conservation of momentum in a glancing multiball collision. Direct flipper shots into bumpers on Thunder Lab and Mirage checked that fast glancing rebounds stayed within 1,400 playfield units per second and still picked up sidespin. Short pulls from 0.15 to 0.55 seconds rolled back. Pulls from the green mark to full power cleared the lane at increasing speeds. Both return lanes on every table were checked at three speeds for a smooth roll across the hinge.

The macOS playtests used 24 launches on each table with evenly spaced plunger strengths from the green mark to a full pull. A software player read the ball position and pressed the same two flipper controls as a player, with eight timing offsets. Physics ran at 240 Hz and decisions at 60 Hz. Each trial ended at the first unsaved drain or 40 seconds. These figures describe the automated player’s results.

Lengths and live seconds are averages per launch. Lengths sum the distance of all balls, including travel along ramps. One length is 740 playfield units. Teleport jumps and relaunches are excluded. Live seconds count once even when multiple balls are active. The last four columns are totals across the 24 trials. A return reaches the lower field below y = 590 after leaving the shooter lane. A climb reaches y < 295 after a return without a fresh launch.

Shot counts include both lit and unlit completions of the gold arrow shot.

| Table | Lengths | Live seconds | Returns | Climbs | Multiball starts | Shots |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Sunset Speedway | 47.0 | 31.6 | 378 | 327 | 17 | 54 |
| Pearl Diver | 37.5 | 36.0 | 151 | 134 | 0 | 71 |
| High Noon | 28.6 | 30.3 | 96 | 66 | 0 | 37 |
| Lantern Grove | 33.5 | 37.5 | 216 | 199 | 0 | 101 |
| Frost Peak | 33.2 | 34.9 | 161 | 146 | 0 | 23 |
| Starfold | 36.3 | 35.2 | 272 | 251 | 0 | 41 |
| Spellbound | 24.8 | 24.3 | 113 | 77 | 0 | 28 |
| Thunder Lab | 24.4 | 24.6 | 144 | 115 | 0 | 19 |
| Mirage | 33.9 | 34.9 | 214 | 197 | 0 | 38 |
| Clockwork | 29.3 | 35.9 | 184 | 173 | 0 | 32 |

The automated player reached both outlanes on all four tables that have them. The left and right outlane counts were Sunset Speedway 20 and 11, High Noon 8 and 8, Spellbound 5 and 1, and Thunder Lab 15 and 8. Each count records a downward crossing past a red arrow. Separate angled shots from above each fork passed behind the raised flipper and drained with ball save off.

The automated player started multiball on 17 of 24 Speedway launches and on none of the other 216 launches. In a separate check, all 120 trials without flipper input drained within 45 seconds. The test player launched saved balls again. At full lift, every flipper has at least one and a half ball diameters of clearance from the slingshot tips, star posts and round bumpers. Separate tests cover quick taps, shot direction after a cradle, inlanes, outlanes, simultaneous drains, the vault, the flower, breakable ice and the other table effects.

Run `cargo test --locked pinball -- --nocapture` to repeat the trials. On Windows or Linux, the GPU test `cargo test --locked pinball_cabinet -- --ignored` renders left, right and off-axis views. The previews check geometry and visibility. A human wearing a headset should still check reach, comfort, latency and perceived scale.

![Ten playfields in selector order](PinballFields.png)
