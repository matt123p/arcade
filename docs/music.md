# Tiny Arcade soundtrack

The arcade plays bundled recordings offline. Open **About** on the home screen
for the [artist credits and recording licences](../CREDITS.md). The links below lead to
the original recordings, including alternate arrangements. Times are rounded for reference.

## Launcher and background music

| Screen | Music | Why it fits and how it repeats |
| --- | --- | --- |
| Launcher | [Vintage Menu](https://opengameart.org/content/vintage-menu) | The long lo-fi arrangement gives the home screen room to breathe. It repeats after about 5:19. |
| Tiny Arcade Solitaire | [Snowland Town](https://opengameart.org/content/snowland-town) | The calm, wintry melody leaves space for card sounds. The longer 118.59 s loop continues across deals and deck changes. |
| Reef Sweep | [Bossa Antigua](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1700069) | Kevin MacLeod’s relaxed guitar and bass accompany the puzzle. The track repeats after about 4:41. |
| Acorn Ascent | [Pleasant Creek](https://opengameart.org/content/pleasant-creek) | The bright woodland theme links the eight stages. Its 101.54 s loop continues through each rescue. |
| Puddle Dash | [Flowerbed Fields](https://opengameart.org/content/flowerbed-fields-loop) | A cheerful chiptune keeps a steady pulse across road, railway and river. The 105.93 s loop continues between frogs. |
| Pinball | Existing arcade tracks | The selector plays Darkness Road. In table order the cabinets use Pure Raceway, Bossa Antigua, Hitman, Pleasant Creek, Snowland Town, Adrift Among Infinite Stars, Neon Underworld, Techno DRIVE!!!, Cold Funk and Darkness Road. See the corresponding tracks on this page for artist and licence details. |
| Prism Break | [Darkness Road](https://opengameart.org/content/darkness-roadremake) | Both versions loop for 88 bars. At 600 units per second the music switches from 120 to 135 BPM on the next downbeat. A new serve or game over brings back the regular version on the next downbeat. |

## Pick a soundtrack

| Game | Default track | Artist |
| --- | --- | --- |
| Volt Vixen | [Neon Underworld](https://www.free-stock-music.com/punch-deck-neon-underworld.html) | Punch Deck |
| Comet Quarry | [Adrift Among Infinite Stars](https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/) | Scott Buckley |
| Ember Ferry | [Hitman](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1300013) | Kevin MacLeod |
| Orchard Coil | [Cold Funk](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1100499) | Kevin MacLeod |

[Techno DRIVE!!!](https://opengameart.org/content/techno-drive) remains available in the track selector. Saved selections take precedence over these defaults. Click the arrows beside the song name or press **[** and **]** to listen to each choice. The player cycles through 19 looping tracks from the arcade and a **No music** option. Volume and mute remain global.

Selections are saved separately in `volt-music.txt`, `quarry-music.txt`, `ferry-music.txt` and `coil-music.txt`. The web version uses the corresponding browser storage keys.

## Nova Patrol

[Oblidivm’s Space Shooter Music](https://opengameart.org/content/space-shooter-music)
keeps the same synth and house sound as the fleet accelerates. The title plays SkyFire
once, then repeats Brave Pilots until launch. Losing a ship leaves the music running.

| Waves | Repeating cue | Seconds |
| --- | --- | ---: |
| 1–3 | Space Heroes | 126.86 |
| 4–6 | Battle in the Stars | 105.47 |
| 7–9 | Without Fear | 99.70 |
| 10–12 | Rain of Lasers | 107.72 |
| 13 onward | Epic End | 113.14 |

A new personal best earns Victory Tune. Otherwise Defeated plays once at game over.

## Playback and assets

The executable embeds 30 stereo Ogg Vorbis files at 44.1 kHz from [assets/music](../assets/music).
The mixer decodes packets as needed and repeats each loop at its file boundary.
It uses short fades at Prism Break’s tempo changes, fades between other cues over 380 ms, remembers playheads across game switches and reduces
volume while paused. **0** mutes or restores music, **− / +** adjust volume and **M**
controls game effects independently.

The [credits](../CREDITS.md) describe the audio edits. Keep the original source, artist,
licence and edit information there when replacing a recording. About reads that file directly.
