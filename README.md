# Moonridge Arcade

**[Play Moonridge Arcade in your browser](https://matt123p.github.io/arcade/)**

Open **Moonridge Arcade.app** on this Mac or run `cargo run --release --locked`. Click or tap a game, use the arrow keys and Return, or choose a game with a controller and press **A**.

![Moonridge Arcade launcher](docs/Launcher.png)

Choose **Fullscreen** beside **About** on the launcher, then **Exit fullscreen** to return to a window. In the desktop app, **F11** also toggles fullscreen during a game. The browser version shows the button when the browser allows fullscreen.

Click the GitHub icon on the home screen to open the [source repository](https://github.com/matt123p/arcade).

Press **Esc** during play and choose **Quit Game** to end the current run or deal and return to the launcher. High scores and settings are kept.

Click the **four gold squares** to return to the launcher. Look at the top left, or at the bottom of the side panel in Prism Break. In Pocket Rally, return to the garage first.

When you lose a life in an arcade game, the action pauses briefly to show what happened. The last hit stays visible a little longer before the game shows your result or asks for initials.

In the desktop build, press **F3** anywhere to show or hide the FPS counter and its rolling 30-second chart. The overlay starts off and samples rendered frames every quarter second.

The build number below the GitHub icon comes from GitVersion on GitHub Pages. Local builds use `gitversion` when available, otherwise they show the local commit or package version.

## Keyboard, touch and controllers

Use a keyboard on any device, including phones and iPads. In the browser, click or tap the game if it needs keyboard focus.

The browser shows the on-screen joystick only on phones and tablets. Touch laptops keep the full playfield. The main menu, Solitaire and Reef Sweep use direct touch and leave the joystick hidden. In other games, the joystick appears automatically if enabled. Hold a direction with one thumb and use the action buttons with the other. The labels change for each game. Tap the board directly to play cards, reveal tiles or use menus.

Tap the **sliders** button to open **Controller settings**. Turn off **On-screen joystick** to use the full screen. The sliders stay at the lower left so you can switch it back on. The browser remembers your choice.

Connect a USB joystick or pair a Bluetooth controller, then press a button. Windows, macOS and Linux support controllers in the desktop app and in the [browser arcade](https://matt123p.github.io/arcade/). In a browser, including on mobile, the device must be available through the Gamepad API. A green dot on the sliders shows the browser has detected it. Controllers work with the on-screen joystick hidden.

- Use the **left stick** or **D-pad** to move. In Solitaire, move the cursor and press **A** to select a card.
- **A** performs the main action. **X** and **Y** perform secondary actions. In Volt Vixen, **A** fires right, **X** fires left and **Y** pulses. In Pocket Rally, use the right trigger for gas and the left trigger to brake.
- In any pause menu, move with the **arrow keys**, **WASD**, **left stick** or **D-pad**. Confirm with **Enter**, **Space** or **A**.
- **Start** pauses or resumes play. **B** goes back. In the browser, Controller settings show the current button assignments.

## Build browser version

From the arcade directory with a current Rust toolchain and Python 3, run

```sh
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory target/web
```

Open [Moonridge Arcade](http://127.0.0.1:8080/) in a browser with WebGL 2.
Click the arcade or press a game key to start audio. Browser shortcuts such as **Ctrl+F5** remain available. Function keys go to the browser. The browser keeps settings, high scores and the
Solitaire deal in local storage for this site and port, independently of desktop saves.

The build script uses the matching `wasm-bindgen` CLI on your PATH or installs it
locally in `target/web-tools` on first use. The first build can take several minutes.
Run `./build-web.sh` again after code or asset changes and refresh the page.

To host the game, serve the contents of `target/web/` together over HTTP or HTTPS
with `.wasm` served as `application/wasm`. Opening the HTML file directly will
prevent the browser from loading the module. The initial download includes the
full soundtrack. No external asset server is required.

## About and credits

Copyright © 2026 Matt Pyne. The arcade code is licensed under the [GNU GPL version 3 or later](LICENSE).
Open **About** on the home screen for the [recording credits](CREDITS.md),
[third-party software notices](THIRD-PARTY.txt), font licences and GPL. Use Tab to change
sections, the arrow keys to turn pages, Page Up or Page Down to skip ten pages and Esc to return.

## Music

Click **Music** in the launcher or press **0** anywhere to mute or restore the music. Use **−** and **+** to change the volume in 10% steps. **M** toggles the current game’s effects independently. The arcade remembers the music setting in `music.txt` alongside your saved games.

Tracks crossfade as you switch games and resume where you left them. Music gets quieter when you pause a race or an action game and fades out when you switch to another app.

In **Volt Vixen**, **Comet Quarry**, **Ember Ferry** and **Orchard Coil**, click the music arrows at the bottom right or press **[** and **]**. Each game remembers its own choice of 19 tracks or **No music**. You can change the track before starting, while playing or during a pause.

Each game credits its music at the bottom of its start screen. Solitaire, Prism Break and Reef Sweep show the credit for five seconds the first time you open them in a session. Open **About** on the launcher to see all the credits and licences at any time.

The [soundtrack guide](docs/music.md) links to the recordings and explains the music for each game, lap and wave.

## Reef Sweep

![Reef Sweep in the Shallows](docs/ReefSweep.png)

Reveal every safe tile to clear the reef. The first reveal and its immediate neighbors are always safe. Each number counts mines in the eight surrounding positions, including diagonals.

| Key | Board | Size | Mines |
| --- | --- | --- | --- |
| **1** | Shallows | 9 × 9 | 10 |
| **2** | Lagoon | 16 × 16 | 40 |
| **3** | Trench | 30 × 16 | 99 |

- Click to reveal a tile. Right-click to place or remove a flag, or click **Reveal mode** to switch to **Flag mode**. With the keyboard, use the arrows, **Space** to reveal and **F** to flag.
- Click an open number when its flag count matches to reveal the other neighbors. A misplaced flag can expose a mine.
- **P** pauses and hides the board. **Esc** pauses during play. Press it again to return to the arcade. **R** or **New board** starts fresh.
- The timer starts on the first reveal. Your fastest clear for each difficulty is saved locally in `reef-times.txt`.

## Comet Quarry

![Comet Quarry with glowing rock outlines and loose diamond-shaped gems](docs/CometQuarry.png)

Press **Space** to launch. Turn with **← / →**, thrust with **↑**, brake with **↓** and hold **Space** to fire. WASD works too. You keep drifting after you release thrust. The ship, shots and rocks wrap around the edges.

Break every rock to clear the belt. The jagged outlines mark solid rocks. Large rocks split in two for 40 points, medium rocks for 70. Small rocks release diamond-shaped gems and earn 120. Fly through a loose gem within seven seconds for 275 more. The dotted circle protects you for two seconds after launch or a crash.

## Ember Ferry

![Ember Ferry flying between the orange edges of a wireframe cavern](docs/EmberFerry.png)

Press **Space** to start. Tilt with **← / →**, then tap **↑** to thrust in that direction. Release the tilt control to level out. Hold **↓** to brake. WASD also works. Hold **Space** to fire downwards and steer to angle the shots.

- Rescue the green pods for 300 points each. They refill the fuel bar above your ship. Thrust and braking use fuel.
- Avoid the bright orange edges of the cavern and the red sentries. You can fly across the faint mountain outlines in the distance. Destroy a sentry for 200 points.
- Once everyone is aboard, follow the green arrows. Brake and level out until both landing lights are green. Touch down on the striped pad for 500 points plus up to 500 more for spare fuel. Landing early refuels the ship.

## Orchard Coil

![A centipede gathering fruit in Orchard Coil](docs/OrchardCoil.png)

Press **Space** to start. Steer the centipede with the **arrow keys**, **WASD** or a click in the direction you want to turn. Hold **Space** for a burst of speed. You can queue two turns. The centipede cannot reverse into its own body.

Eat eight fruits to clear the garden. Each fruit earns 100 points and grows the centipede by one segment. A golden pear appears for five seconds after the third and sixth fruits. Catch it for 400 bonus points and an extra segment. Avoid the fence, rocks and your own tail. Five garden layouts cycle as you speed up.

All three games start with three lives and pay 500 points per remaining life for clearing a stage. **P** pauses or resumes, **R** restarts while paused, **L** opens the scores, and **Esc** pauses during play. Press it again to return to the launcher.

## Prism Break

![Prism Break on the Aurora court](docs/PrismBreak.png)

Move the paddle with the **mouse**, **← / →** or **A / D**. Follow the dotted guide and **click** or press **Space** to serve. Hit near the middle of the paddle for a steep return or use either end to send the ball across the court.

- Each run starts with a random choice of [ten neon backgrounds](docs/PrismCourts.jpg) and five colour palettes. Clear a court to change both, or press **B** to cycle through the scenery while keeping your colours.
- Break bricks without touching the paddle to raise the multiplier up to **×8**. Silver bands take an extra hit.
- Catch the capsules from diamond bricks. **Pink** adds two balls, up to five. **Blue** widens your paddle for 14 seconds. The blue ends wobble faster over the last three seconds, and you keep the full width until the timer hits zero.
- **Gold** puts a [single-use force field](docs/PrismShield.png) across the bottom of the court. It flickers when a ball looks likely to miss and steadies if you move to catch it. A miss bounces the ball back and [shatters the field](docs/PrismShatter.png).
- You start with three lives. You lose a life when the last ball drops. Clearing a court earns 1,000 points for each life left. Eight different layouts cycle with faster serves.
- **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the arcade.
- **L** shows the local top ten. Enter three initials after a qualifying run and press **Return** to save them in `prism-scores.txt`.

## Volt Vixen

![Volt Vixen facing the Tidal guardian](docs/VoltVixen.png)

Press **Space** to launch. Fly with the **arrow keys** or **WASD**. Hold **Z** to shoot left and **X** or **Space** to shoot right. Hold **Z** and **X** together to cover both sides at a slower rate. Gold chevrons warn of drones approaching from behind.

The [five wave enemies](docs/VoltFleet.png) appear above the Start button. Blue darts fly straight. Pink wasps weave and aim single shots. Purple squids fire pairs with a gap down the middle. Orange tanks take five hits and fire three-shot fans. Teal cruisers take 14 hits and fire four shots at once.

| Level | First challenge | Second challenge |
| --- | --- | --- |
| 1 | Line up straight-flying darts. | Dodge return fire after a kill. |
| 2 | Track weaving wasps. | Slip between the guardian’s paired shots. |
| 3 | Dodge squids firing from moving lanes. | Find gaps in expanding rings of bombs. |
| 4 | Take down one armored cruiser. | Target the guardian’s orbiting [escort](docs/VoltEscorts.png). |
| 5 | Dodge the tank’s three-shot fan. | Handle formations of up to three aliens. |
| 6 | Watch for an aimed fan after every two rings. | Destroy the bouncing [reactor fragments](docs/VoltFragments.png). |
| 7 | Clear replacement escorts. | Dodge fire from the fragments. |
| 8 | Hold **Z** to shoot the first wasp arriving from the left. | Fight two escorts orbiting the guardian. |

Level nine sends a pair from the left. From level ten, three waves approach from behind and each district has its own guardian attack pattern.

Each level limits the combined threat from incoming drones, guardians and live bombs. When the sky gets crowded, fewer drones enter and enemies delay their volleys.

Watch for return fire. Every other distant enemy you shoot down before it fires sends a bomb at your last position. Move up or down to dodge it. Close-range kills and pulses are safe from return fire. The [fireballs from destroyed drones](docs/VoltBlast.png) are harmless.

- Start with a single shot in each firing direction. Collect a [glowing hexagon](docs/VoltPowerups.png) for twin shots. Collect another while powered up for a narrow four-shot fan. Green adds spread and gold increases firing speed. The second pickup always adds the missing upgrade. With both active, pickups refresh the matching effect.
- Every eighth on-screen kill drops a pickup. Once you reach eight kills, guardians also drop one at half health. Each upgrade lasts nine seconds. The bars at the top show the remaining time. Kill progress, uncollected pickups and active upgrades carry over between districts.
- Both upgrades together make your jet 40% larger. A bomb strips all active upgrades and spares your life. A direct collision with an alien still costs a life.
- Destroy six drones to light up **C READY**. Press **C** to clear hostile shots and destroy drones. A pulse also deals 18 damage to a guardian or three damage to each surviving fragment.
- Every level starts with a **3–2–1** countdown. Once the guardian or its last fragment explodes, the sky clears and the next countdown begins automatically. Your jet keeps its position and facing.
- The strip across the sky fills as you fly. At the end of each district, aim at the guardian’s central reactor. The fox, manta and horned skull give way to a crab, moth, jellyfish, solar rotor, raptor and spider. From level ten, rotating stations vary their solar arrays and orbit each level.
- Guardian health starts at 66 and rises by 22 per level through level four, then by 6 per level through level ten. The stage display shows current and maximum guardian HP. As the guardian takes damage, parts break off and tumble away harmlessly.
- Each escort takes eight hits. From level seven, the reactor checks for missing escorts after 12 seconds and every eight seconds thereafter. It can launch one replacement at a time.
- The reactor splits into two fragments at level six, three at level eight and four at level ten. Each takes six hits. Destroy them all to finish the district.
- A basic drone earns 150 points, a tank, escort or fragment 350, a cruiser 600 and a guardian 3,000. Clearing a district adds 500 points per remaining life and restores one life, up to three. The districts repeat with tougher enemies.
- **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the arcade. **L** opens the local top ten. Scores include active flight time across all districts. Pauses, crash animations and stage transitions stop the clock. Older scores show a dash for time.

## Puddle Dash

Guide three frogs home through seven kinds of weather. Cross the road, wait on the verge while the railway lights flash red, then ride moving logs and rafts across the river. Hop up between the arrows at an empty lily pad to claim it. Each frog needs a different pad.

![Spring Showers with a passing train and a crocodile in the middle current](docs/PuddleDash.png)

**Watch for yellow eyes and teeth.** One of the logs is a crocodile. You can ride its back, but landing on its head costs a life, even when the jaws are closed.

| Stage | What to watch for |
| --- | --- |
| 1 · Spring Showers | The middle current speeds up and slows down. |
| 2 · Summer Heat | Open-top cars travel in pairs. Wait for the gap after the second car. |
| 3 · Autumn Gusts | Blowing leaves show which way the wind will push a forward or backward hop. |
| 4 · Cold Snap | A second train follows the first through the mist. Wait for green. |
| 5 · Snow Day | Snow piles up on your hat and slows your next hop. Hop again to shake it off. |
| 6 · Frozen Crossing | Sideways hops end in a skid. Leave room to stop on the log. |
| 7 · Thunder Bay | Yellow stripes warn of a lightning strike. Leave that stretch of water before it turns blue. |

The frog changes clothes for each stage. Watch it tap a foot, yawn, shiver, wipe away sweat or flinch when danger gets close.

- Press **Space** to start. Tap an arrow key or **WASD** to hop one space. Hold to keep hopping, or click in the direction you want to go.
- A vehicle hit, a missed log or drifting off the river costs a life. You have three lives. The pads you already filled stay occupied after a miss.
- Earn 25 points for each new row on the way to a pad, 500 for arriving and up to 500 more for speed. Fill all three pads for another 1,000 points. The weather cycles after stage 7. Traffic spacing keeps changing and speeds increase through stage 10.
- **P** pauses or resumes. Press **R** while paused to restart. **M** toggles effects, **L** shows scores and **Esc** pauses during play. Press it again to return to the arcade.

## Acorn Ascent

Rescue the chick at the red flag across eight woodland stages. The route changes from the branching ladders of Pine Switchbacks to the spring jumps of Mushroom Falls and the broken platforms of Canopy Crown. You start with three lives and get a short spell of protection after each hit.

![A rabbit jumping above a rolling acorn](docs/AcornAscent.png)

- Press **Space** to start and jump. Use **← / →** to run and **↑ / ↓** to climb. **WASD** also works.
- Jump across gaps marked with gold stripes. On a red mushroom, press **Space** or **↑** to bounce to the branch above.
- Watch the squirrel lift an acorn and swing its paw. The acorn arcs down to the top branch before it rolls. Brown acorns fall through gaps and can land on you. From stage 2, faster golden acorns hop across the gaps.
- Earn 75 points for jumping over an acorn, 100 for reaching a new platform and 200 for each themed collectible. Look for carrots, peaches, blueberries, stars, amber, snowflakes, flowers and apples across the eight stages. A rescue earns 500 points plus a speed bonus that starts at 1,000 and drops by 20 each second.
- Look for gold-ringed power-ups on higher branches, sometimes beyond the next ladder. Each lasts six seconds. A bouncing star counts down the final three. The umbrella swings toward incoming acorns and bounces them away. A cookie speeds up running and climbing. A balloon protects you from acorns but makes you jump automatically each time you land. Steer in the air and hold **↑** or **↓** as you land at a ladder to climb.
- Jump over red pipes to avoid a trip back to the start. You keep your points and lives. Fast red beetles cost a life even during a power-up. Watch your ears when passing under acorns!
- Each rescue starts a new stage. After stage 8 the layouts repeat. Acorns get faster and the time between throws gets shorter up to stage 11.
- **P** pauses or resumes. **R** restarts a paused run, **M** toggles effects and **Esc** pauses during play. Press it again to return to the arcade.

![Mushrooms and broken branches in Firefly Hollow](docs/FireflyHollow.png)

## Arcade high scores

Nova Patrol, Acorn Ascent, Puddle Dash, Volt Vixen, Prism Break, Comet Quarry, Ember Ferry and Orchard Coil each keep a local top ten. Press **L** to open the table, or click **Best** where available. Opening it during play pauses the run. Press **Esc** to close the table, then **P** to resume.

At game over, a qualifying score brings up the last initials you saved in any arcade game. Press **Return** to reuse them or type three letters to replace them. To edit one letter, use **← / →** to select it and **↑ / ↓** to cycle through A–Z. You can also click the arrows. Press **Return** to save or **Esc** to skip without changing the default. The table highlights your entry and shows your wave or stage. Earlier scores win ties.

The browser stores scores, settings and initials in `localStorage` under keys starting with `moonridge:`. Desktop builds keep `initials.txt` alongside the score files. The arcade also remembers each game's sound effects setting, Pocket Rally garage choices and Reef Sweep difficulty.

![Three-letter arcade initials entry](docs/Initials.png)

The tables start empty. Moonridge stores confirmed entries in `nova-scores.txt`, `acorn-scores.txt`, `puddle-scores.txt`, `volt-scores.txt`, `prism-scores.txt`, `quarry-scores.txt`, `ferry-scores.txt` and `coil-scores.txt` in the same folder as the Solitaire saves. Nova Patrol keeps its existing personal best separately.

## Nova Patrol

Defend the pink line with three ships. The robots sweep across the sky, drop at each turn and speed up as their numbers dwindle. Keep moving to dodge aimed shots. Both sides can chip away at the four blue barricades. Clear the fleet to rebuild them and start a faster wave.

![Nova Patrol in play with a gold triple-shot pickup](docs/NovaPatrol.png)

- Press **Space** to launch. Steer with **← / →** or **A / D** and hold **Space** to fire. With a mouse, click **Launch**, then hold the left button and drag to steer and fire.
- Each run starts with a random sky and colour palette. Both change when the next wave arrives. Press **B** to cycle through [all ten skies](docs/NovaWaves.jpg) while keeping your colours.
- Catch a gold diamond for six seconds of triple fire and 150 points. The robots are worth 25, 50, 75 and 100 points from bottom to top. Clearing a wave adds 500 times the wave number.
- **M** toggles effects. **P** pauses or resumes. Press **R** while paused to restart. **Esc** pauses during play. Press it again to return to the launcher. Switching to another app pauses the run too.

A run ends when the fleet reaches the line or you lose your last ship. Press **Space** to play again. Moonridge saves your personal best locally in `nova-best.txt` beside the Solitaire saves.

## Pocket Rally

Race six toy vehicles over three laps in ten miniature worlds. Choose one to four local drivers in the garage. The computer fills the remaining places with random cars.

Each driver has a top-down camera that follows their car. Two players race side by side. Three or four players get a view in each corner, with a live course overview in the fourth corner for three players. Follow the white arrows along the kerbs.

- **Touch joystick** supports one local driver. Tap the arrows on your card or steer to pick a car, then tap **Ready**.
- **Keyboard** supports one or two drivers. When one driver uses the keyboard, WASD and the arrow keys both control that car. With two keyboard drivers, player 1 uses WASD and player 2 uses the arrow keys.
- **Joysticks** support one driver per connected controller. Press a button on each controller so the browser detects it. Use up and down to change the player count.
- **Mixed play** supports up to four drivers, including up to two sharing the keyboard. With multiple possible combinations, use **Switch devices**, **Tab** or **Y** to cycle through them. On mobile, press a physical key to make the keyboard available.

Each player card shows its assigned device. Only that device can change the car or confirm the choice. Once ready, use the back control to unlock your car. The race starts automatically when everyone is ready.

Point where you want to drive on the screen. For example, **↓** or **S** turns the car toward the bottom of the screen. Hold two directions together for diagonals. Analog sticks support any angle. The car straightens when it reaches the requested heading and eases off for sharp turns.

| Device | Choose car | Ready | Back | Drive | Gas | Brake / reverse | Jump |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Keyboard 1 | A / D | W or Space | S | WASD | E | Q | Space |
| Keyboard 2 | ← / → | ↑ or Enter | ↓ | Arrow keys | / | . | Enter |
| Joystick | Left / right | A or right trigger | B or left trigger | Left stick or D-pad | A or right trigger | B or left trigger | X or Y |
| Touch | Tap arrows or steer | Ready | — | Point the stick | Automatic | Brake | Jump |

The car accelerates automatically while you point. Release to coast. Hold gas for extra speed or hold brake to stop and then reverse.

Rivals get a fresh mix of driving styles each race, including rematches. Some launch quickly, others turn in earlier or take a wider line. Watch for drivers who go out of their way for a power pad. You can often slip past while they chase it.

![Pocket Rally garage with Sport rivals selected](docs/Garage.png)

Click **Rivals** or press **R** in the garage to change the computer drivers. **Sport** is the default. Use extra throttle on the straights to get ahead. **Relaxed** rivals take corners more cautiously, miss more power pads and attempt fewer shoves. **Expert** gives you the quickest, most aggressive field. Rivals can bump each other just as readily as human players. The game saves your choice. Even with four local players, two computer rivals join the race.

### Jumps and hazards

Tap **Jump** to clear a hazard. Hold the button for a single jump, then release it before jumping again. Drive over **orange ramps** at speed to jump automatically. Line up before takeoff. You can steer a little in the air, but braking and acceleration resume when you land. A jump can clear a rival or an animal crossing. Watch your shadow to see where you’ll land.

If you jump over the kerb, follow the gold arrow to get back on the road within **five seconds**. If time runs out, your car explodes and returns to the track.

- **Water, coffee and orange juice** slow your car and make it briefly aquaplane. Watch for the tipped coffee mug on Desktop Dash and the juice carton on Backseat Rally.
- **Oil** from a leaking can stops you steering until your tyres clear the slick. You can still brake or jump.
- **Paint** slows your car on Bedroom Floor and Chalk Chase. Paint, coffee, juice, syrup and chocolate leave coloured tracks only under tyres that touch the spill. Each trail fades as its tyre rolls clean.
- **Loose sand** slows you down on Beach Break. Hit the [raised crest of a dune](docs/RallyDune.png) at speed to jump. Star Circuit has lunar dunes too.
- **Chalk drawings**, **syrup** and **melted chocolate** slow you down on their respective courses. Grip and Shield protect against all these surface effects except dune jumps.
- **Striped holes** swallow your car and delay you while it returns just past the hole.
- **Green chevrons** give you a burst of speed.
- **Themed bumpers** such as pushpins, snooker balls and beach balls knock you sideways.

These hazards change position between races and stay in place for all three laps.

![Coffee spills from a tipped mug on Desktop Dash](docs/RallyCoffee.png)

![Pink paint coats the tyres on Chalk Chase](docs/RallyPaint.png)

| Course | Setting | Orange ramps per lap |
| --- | --- | ---: |
| 1 · Desktop Dash | Computer, keyboard, mouse and stationery | 0 |
| 2 · Dinner Dash | Pizza and coffee on a checkered tablecloth | 1 |
| 3 · Bedroom Floor | A teddy bear and ticking alarm clock on a rug | 1 |
| 4 · Snooker Table | Green baize, cue and a triangle of reds | 0 |
| 5 · Vinyl Valley | A spinning record between two speakers | 0 |
| 6 · Backseat Rally | Seat belts, sunglasses and a road map | 1 |
| 7 · Beach Break | A parasol and towel by the surf | 2 |
| 8 · Chalk Chase | Blackboard with chalk and geometry sketches | 0 |
| 9 · Candy Curl | Wrapped sweets on candy stripes | 1 |
| 10 · Star Circuit | A rocket among planets and stars | 0 |

The roadster has the highest top speed. The tank turns quickly and holds its ground in a collision. The buggy is light and nimble. The pickup balances speed and grip. Players keep their colour when they change vehicles.

Each course has three animal crossings. Watch for a cat lighting up the keyboard on Desktop Dash, a mole popping out of a snooker pocket or a crab scuttling around a starfish on Beach Break. On its next trip, each animal takes the same path back to its hiding place.

![Three local views and a live overview on Beach Break](docs/Racing.png)

### At the finish

The last human driver across the line locks in the results. The toys coast past the chequered stripe as the crowd cheers. The finish banner shows each local player’s place, then the top three toys take the podium and the full standings appear.

Click **Skip** on the finish banner or press **Return**, **Space** or **Esc** during the celebration to see the results straight away. Once the standings settle, choose what to do next.

- **Next race** (**Return** or **Space**) starts the course named on the button. Star Circuit leads back to Desktop Dash.
- **Replay race** (**R**) restarts the same course. Both racing options keep your players, toys and difficulty.
- **Exit to garage** (**Esc**) returns to setup with the course you just raced selected.

![Beach Break podium and six-driver results](docs/RallyPodium.png)

### Pinball scoring

Your finish time decides the race. A gold star on the results screen marks the highest points total, including ties. Each driver starts every race at zero. Press **Esc** to check the points guide.

| Target | Points | What happens |
| --- | ---: | --- |
| Gold light | 50 | Roll over it to flash your colour and ring a bell. |
| Rival | 75 | Land a hard hit. The driver moving into the collision earns the points after a short cooldown. |
| Power pad | 100 | Pick up the power shown on the pad. |
| Pink star bumper | 250 | The spring kicks your toy across the road. The angle depends on where and when you hit it. |
| Animal crossing | 500 | Meet an animal on the road and it hops up, sending your vehicle spinning. Jumping over it avoids the spin and earns no points. |

Each driver can score once per light, bumper and pad per lap, and once per animal crossing. The floating numbers add up quick combinations. A shield softens the kick from bumpers and animals.

### Power pads

Aim the centre of your toy at a coloured pad while moving forward. Each course has 16 pads, four of each type, spread across both sides of the road. Each driver can collect each pad once per lap. A new pickup replaces the active one. Watch the coloured ring around your toy to see how much time remains.

| Pad | Effect | Duration |
| --- | --- | --- |
| Mint chevrons · Turbo | Accelerate faster and reach a higher top speed. | 1.15 s |
| Blue shield · Shield | Resist shoves and keep your tyres planted on impact. | 3 s |
| Orange hammer · Ram | Hit harder and push rivals out of their lane. | 3 s |
| Purple tread · Grip | Turn more sharply and slide less. | 2.5 s |

- Follow the white arrows clockwise. The matching coloured triangle marks each human driver's toy. You can reverse and turn around without being reset to the centre of the road.
- Hit a rival's side or rear corner to knock it off line. A heavy vehicle has the advantage. Scraping the rails slows you down.
- The leaderboard shows the running order and lap number. The race ends when all human players finish. Any remaining computer drivers are ranked by distance.
- **Esc** or **P** pauses and resumes. **M** toggles effects. From pause, choose **Restart race**, **Garage** or **Quit Game**. Use the **four gold squares** or **Esc** in the garage to return to the launcher.
- In the garage, use **1–4** to select an available player count, **[** and **]** or the shoulder buttons to change course and **R** for rival difficulty.
- If a driver's controller disconnects, the race pauses. Reconnect it to resume or return to the garage to change devices.

## Moonridge Solitaire

Play Klondike with configurable rules and animated decks. Click the four squares at the top left of the table or press **F1** on desktop to return to the arcade. Your deal and clock stay paused while you play Pocket Rally.

![Moonridge Solitaire opening deal](docs/Moonridge.png)

### Card Designs

Click **Card Designs** at the bottom left of the table, press **D**, or open the **Card Designs** tab in Settings. Choose a pair of cards and press **Apply changes**. Switching decks keeps your cards, clock, score and undo history. If you also change the game rules, the button tells you that applying them starts a new deal.

![The twelve illustrated card designs](docs/Modes.png)

The selected card back animates in the gallery. On the table, watch the stock at the top left. Night is the default.

![Winter snowfall, rippling waves in Boats and twinkling Xmas lights](docs/Card-backs.gif)

- **Winter** has falling snow at two depths. **Xmas** has tree lights that twinkle at different rates.
- **Boats**, **Night**, **Evening** and **Holiday** have ripples shaped to the sea, lake, river and beach.
- In **Easter**, the rabbit blinks. In **Summer**, a bee hovers above the sunflowers.
- **Morning** has birds in flight. In **Day**, a hot-air balloon drifts over the hills.
- In **Cars**, a reflection crosses the side window. In **Planes**, the clouds drift and the wing light flashes.

The same setting controls the faint stars and drifting lights over the forest. Click **Animation on** to switch the effects off, or **Animation off** to turn them back on. The setting leaves dealing and flipping intact. Motion pauses while another window has focus.

### Game settings

Click the sliders between sound and help, or press **S**. The clock pauses while you choose the rules. **Apply & start new deal** replaces the current game. **Cancel** or **Esc** keeps it. **Reset defaults** selects the original rules for review.

| Setting | Choices | Default |
| --- | --- | --- |
| Cards per draw | Turn over one or three cards, or all remaining cards if fewer are left. | One |
| Stock passes | One pass, three passes, or unlimited. The first pass counts, so three passes allow two recycles. | Unlimited |
| Empty columns | Start with a king or allow any card, including the first card of a run. | Kings only |
| Foundation moves | Allow cards to return to columns or lock them in their foundations. Undo still works. | Allowed |

![Game settings](docs/Settings.png)

### Play

Build each foundation from ace to king in the suit shown. In the seven columns, build downward in alternating colors. Drag any face-up card with the run beneath it, or click the card and then its destination.

- Double-click or right-click an exposed card to send it to its foundation.
- Click the stock to draw. Only the top waste card is playable. Click the empty stock to recycle the waste if another pass is available.
- Every new shuffle is played through before it is offered. You can still reach a dead end. Undo or restart to try a different route.
- Hints mark the source in gold and the destination in mint. When drawing is suggested, the stock lights up.
- Finish becomes available when the stock and waste are empty and all remaining cards are face up. Music fades out while the cards move automatically and returns at your chosen volume when the last card lands or you cancel. Card sounds still follow your effects setting.

| Key | Action |
| --- | --- |
| Space | Draw or recycle |
| Z / Y | Undo / redo |
| H | Hint |
| F | Finish |
| R / N | Restart / new deal |
| M | Toggle effects |
| D | Card Designs |
| S | Game settings |
| L | High scores |
| ? | Show rules |
| Esc | Pause or resume the deal, or dismiss an open dialog |
| Return | Confirm a dialog |

The clock starts on your first move and pauses while a dialog is open or the window loses focus.

On normal exit, the game saves the rules, deal, moves, elapsed seconds, deck, animation and effects settings. On macOS the file is `~/Library/Application Support/Moonridge/last-game.txt`. Reopening a completed game starts a fresh deal with the same rules and appearance. Older saves use Night with animation enabled.

### High scores

Click the trophy beside the score or press **L** to see your ten best wins for **Draw One** and **Draw Three**. The other rule settings share those tables. After a win, click **High scores** to see your new entry highlighted. **Back** or **Esc** returns to the win screen or your paused deal.

Each revealed card adds 5 points and each card in a foundation is worth 10. A win earns 625 points plus 1 point for every full second left on a ten-minute target. For example, a win in 4 minutes earns 985 points. Higher scores rank first, followed by fewer moves and then faster times.

Moonridge saves qualifying wins locally in `high-scores.txt` beside the saved game. The table starts empty.

![Example high scores with the latest win highlighted](docs/Scores.png)

## Development

Use a current stable Rust toolchain and a GPU supported by wgpu. The Mac build uses Metal. Linux desktop builds require ALSA and udev development files (on Debian or Ubuntu, install `pkg-config libasound2-dev libudev-dev`). Sound is optional at runtime. The Rust source embeds the fonts and soundtrack and synthesizes sound effects locally. No network connection is needed to play.

```sh
cargo test --locked
cargo test --locked check_full_soundtrack -- --ignored
cargo test --locked only_card_backs_shimmer -- --ignored
cargo clippy --locked --all-targets -- -D warnings
cargo run --release --locked -- --solitaire
cargo run --release --locked -- --racing
cargo run --release --locked -- --shooter
cargo run --release --locked -- --climb
cargo run --release --locked -- --crossing
cargo run --release --locked -- --volt
cargo run --release --locked -- --reef
cargo run --release --locked -- --preview target/reef.png reef 1
cargo run --release --locked -- --prism
cargo run --release --locked -- --quarry
cargo run --release --locked -- --ferry
cargo run --release --locked -- --coil
cargo run --release --locked -- --preview target/quarry.png quarry 1 5.5
cargo run --release --locked -- --preview target/ferry.png ferry 1 3.53
cargo run --release --locked -- --preview target/coil.png coil 1 2.82
cargo run --release --locked -- --preview target/prism.png breakout 8 3.5
cargo run --release --locked -- --preview target/volt.png volt 2 29.25
cargo run --release --locked -- --preview target/puddle.png crossing
cargo run --release --locked -- --preview target/ascent.png ascent 7
cargo run --release --locked -- --preview target/battle.png battle 5 3.35
cargo run --release --locked -- --preview target/launcher.png launcher
cargo run --release --locked -- --preview target/about.png about
cargo run --release --locked -- --preview target/race.png race 2
cargo run --release --locked -- --preview target/boats.png boats
./package-macos.sh
```

The macOS script builds for the local CPU, generates the icon, and ad-hoc signs the app for local use. It does not notarize the bundle for distribution.

The [Moonridge Arcade skill](skills/moonridge-arcade/SKILL.md) covers controls, menus, animation, life loss, scoring, sound and integration for new and existing games. Invoke it in Codex with `$moonridge-arcade`.

- `src/main.rs` manages the window, input and game switching. `src/launcher.rs` draws the game chooser.
- `src/cabinets/` contains Volt Vixen, Comet Quarry, Ember Ferry and Orchard Coil. They share stage controls, the music picker, scoring and life-loss timing.
- `src/neon.rs` and `src/neon.wgsl` animate the backgrounds for Nova Patrol and Prism Break.
- `src/reef/` contains Reef Sweep board generation, clue logic, controls and underwater artwork.
- `src/prism/` contains Prism Break physics, court layouts, paddle controls and graphics.
- `src/music/` contains the soundtrack cues, streaming Vorbis decoder and playback controls.
- `src/crossing/` contains Puddle Dash movement, traffic, river currents and animated models. It shares the stage controls and score display in `src/stage_ui.rs` with Acorn Ascent.
- `src/climb/` contains Acorn Ascent movement, collisions, stage layouts, character models and interface.
- `src/leaderboard.rs` handles the shared initials editor and top-ten tables.
- `src/shooter/` contains the Nova Patrol simulation, controls, robot and ship models, and interface.
- `src/racing/` contains the race simulation, toy meshes, course scenery, garage and race interface.
- `src/solitaire/` contains the Klondike rules, save replay, high scores, card art, animated themes and interface.
- `src/render.rs`, `src/model.rs`, `src/canvas.rs`, `src/audio.rs` and `src/storage.rs` provide shared rendering, geometry, typography, sound and local saves. Font licences are in `assets/`.

The preview command renders an isolated scene without updating saved games. For `volt`, `quarry`, `ferry` and `coil`, pass a stage number and optionally elapsed seconds. Omit seconds to see the start panel. For `battle`, `patrol`, `prism` and `breakout`, add a wave or court number and elapsed seconds (up to 30) to preview the animated scenery. Previews keep a fixed order so you can reproduce a screenshot. Levels 1–10 use the original colours, followed by ten each in Sunset, Lagoon, Electric Violet and Citrus. Try `battle 5 3.35` for the black hole or `breakout 8 3.5` for the mirrorball.

Use `launcher` for the arcade, `patrol` for the Nova Patrol title screen or `battle` for a wave in progress. Use `initials` or `patrol-scores` for a sample score entry and table, and `climb` or `ascent` with an optional stage number from 1 to 8 for Acorn Ascent. Add elapsed seconds after the stage to capture a throw, as in `ascent 1 1.12`. Use `puddle` for the Puddle Dash start screen or `crossing` with an optional stage and elapsed seconds. Try `crossing 5 4.5` for snow or `crossing 7 4.75` for lightning. Try `volt 2 29.25` for the Tidal guardian. Use `prism` for a ready serve or `breakout` for a rally in progress. Try `shield 1 0.50` to see the wide paddle and a threatened force field, then `shield 1 0.86` to see it break. For Pocket Rally, use `garage`, `grid`, `solo`, `duo`, `trio`, `race` (four players), `pause` or `results` and an optional course number from 1 to 10. For `race`, pass the elapsed race time in seconds after the course number. For `results`, the time starts when the last player finishes. Try `results 7 0.86` for the finish banner or `results 7 4.2` for the podium. With no scene name it shows the opening Solitaire deal. Solitaire previews also accept a card design and actions such as `boats draw draw hint`, `modes`, `settings`, `scores` or `help`.
