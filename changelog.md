# Tiny Arcade changelog

## Unreleased

### Mini-Golf

- Pick any of ten themed nine-hole courses from the new Mini-Golf cabinet. The scorecard shows par and strokes for each hole, and your best round on each course stays on your device.
- Time a putt through spinning windmill sails, dodge penguins or slip a shot under a hopping rabbit. Take a shortcut through a cottage or a curved tunnel, jump a moat or build enough speed to complete a loop-the-loop.
- Play uphill and downhill on all 90 holes. Arrows point uphill and the overhead view shows the elevation profile. Deep sand slows shots that skirt the main obstacle.
- Bank off curved stone borders, read the slope of raised greens and pick a route around rock gardens. Cross waterfall streams on twin bridges, time a gate or jump the water.
- Play from above with a mouse, touch, keyboard or gamepad. In seated VR on Windows and Linux, explore all nine holes together, teleport to scout a shot and return to your ball with one button.

See the [Mini-Golf guide](README.md#mini-golf) for controls, screenshots and course tips.

## v1.0.0

[Play in your browser](https://matt123p.github.io/tiny-arcade/) or download the desktop app below to play offline. Tiny Arcade’s first release brings together eight arcade games, a minesweeping puzzle and Klondike Solitaire. All ten games and their soundtracks are included in every desktop download.

### Choose your download

| Platform | File in Assets | Getting started |
| --- | --- | --- |
| Windows on Intel or AMD | `tinyarcade-1.0.0-windows-x64-setup.exe` | Run Setup, then open Tiny Arcade from Start. |
| Windows on Arm | `tinyarcade-1.0.0-windows-arm64-setup.exe` | Use this installer on Arm-based PCs. |
| Ubuntu or Debian on Intel or AMD | `tinyarcade_1.0.0_amd64.deb` | In the download directory, run `sudo apt install ./tinyarcade_1.0.0_amd64.deb`. |
| Ubuntu or Debian on Arm | `tinyarcade_1.0.0_arm64.deb` | Run `sudo apt install ./tinyarcade_1.0.0_arm64.deb`. |
| Mac with Apple silicon | `tinyarcade-1.0.0-mac-arm64.zip` | Unzip and move Tiny Arcade to Applications. |

Windows Setup installs for the current user without administrator access. The installers are unsigned, so Windows may show a publisher warning. Linux packages target Ubuntu 24.04 and require glibc 2.39 or newer. The Mac ZIP is signed locally but is not notarized, so macOS may block it. On an Intel Mac, use the browser version.

### Pick your first game

- **Nova Patrol** and **Volt Vixen** put you on defence. Hold off waves of robots or fire in both directions above a neon city.
- **Comet Quarry** and **Ember Ferry** reward careful flying. Shatter asteroids to collect gems or steer through narrow caverns.
- **Prism Break** and **Orchard Coil** test your next move. Bank shots into bricks or gather fruit while avoiding your growing tail.
- **Puddle Dash** and **Acorn Ascent** are all about timing. Dodge trains and ride logs, or climb past rolling acorns across eight landscapes.
- **Reef Sweep** offers three minefield sizes. Follow the numbered clues to flag hidden mines.
- **Klondike Solitaire** has Draw One and Draw Three modes, separate best-win tables and animated card backs. Switch games mid-deal and return to the same cards.

### Controls and local saves

Click a cabinet, use the arrow keys and **Enter**, or select a game with the D-pad and **A**. The browser also has touch controls. Leave the launcher idle for 30 seconds to watch demos without affecting your scores or saves.

Press **Esc** to pause or the four gold squares to return to the launcher. Each arcade game keeps a local top ten. Scores, settings and saved games stay on your device. Browser and desktop saves are separate. [Read the privacy policy](https://matt123p.github.io/tiny-arcade/privacy.html).

### Optional seated VR on Windows and Linux

Play at a lakeside desk, in a summer garden or among the stars. Start your headset and OpenXR runtime, then choose **Enter VR** on the launcher. You need a Vulkan-capable GPU. Windows includes the OpenXR loader. On Linux, install `libopenxr-loader1` if needed.

Use either motion controller to select a game. Press **F8** to recenter, or choose **Exit VR** to continue on the desktop. [See controls, game guides and VR setup](https://github.com/matt123p/tiny-arcade/blob/v1.0.0/README.md).
