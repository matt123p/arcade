# Moonridge Solitaire

A Rust desktop game of Klondike. Double-click **Moonridge Solitaire.app** on this Mac, or run `cargo run --release --locked` from the project folder.

![Moonridge Solitaire opening deal](Moonridge.png)

## Card Designs

Click **Card Designs** at the bottom left of the table, press **D**, or open the **Card Designs** tab in Settings. Choose a pair of cards and press **Apply changes**. Switching decks keeps your cards, clock, score and undo history. If you also change the game rules, the button tells you that applying them starts a new deal.

![The twelve illustrated card designs](Modes.png)

The selected card back animates in the gallery. On the table, watch the stock at the top left. Night is the default.

![Winter snowfall, rippling waves in Boats and twinkling Xmas lights](Card-backs.gif)

- **Winter** has falling snow at two depths. **Xmas** has tree lights that twinkle at different rates.
- **Boats**, **Night**, **Evening** and **Holiday** have ripples shaped to the sea, lake, river and beach.
- In **Easter**, the rabbit blinks. In **Summer**, a bee hovers above the sunflowers.
- **Morning** has birds in flight. In **Day**, a hot-air balloon drifts over the hills.
- In **Cars**, a reflection crosses the side window. In **Planes**, the clouds drift and the wing light flashes.

Click **Animation on** to switch the effects off, or **Animation off** to turn them back on. The setting leaves dealing and flipping intact. Motion pauses while another window has focus.

## Game settings

Click the sliders between sound and help, or press **S**. The clock pauses while you choose the rules. **Apply & start new deal** replaces the current game. **Cancel** or **Esc** keeps it. **Reset defaults** selects the original rules for review.

| Setting | Choices | Default |
| --- | --- | --- |
| Cards per draw | Turn over one or three cards, or all remaining cards if fewer are left. | One |
| Stock passes | One pass, three passes, or unlimited. The first pass counts, so three passes allow two recycles. | Unlimited |
| Empty columns | Start with a king or allow any card, including the first card of a run. | Kings only |
| Foundation moves | Allow cards to return to columns or lock them in their foundations. Undo still works. | Allowed |

![Game settings](Settings.png)

## Play

Build each foundation from ace to king in the suit shown. In the seven columns, build downward in alternating colors. Drag any face-up card with the run beneath it, or click the card and then its destination.

- Double-click or right-click an exposed card to send it to its foundation.
- Click the stock to draw. Only the top waste card is playable. Click the empty stock to recycle the waste if another pass is available.
- Every new shuffle is played through before it is offered. You can still reach a dead end. Undo or restart to try a different route.
- Hints mark the source in gold and the destination in mint. When drawing is suggested, the stock lights up.
- Finish becomes available when the stock and waste are empty and all remaining cards are face up.

| Key | Action |
| --- | --- |
| Space | Draw or recycle |
| Z / Y | Undo / redo |
| H | Hint |
| F | Finish |
| R / N | Restart / new deal |
| M | Toggle sound |
| D | Card Designs |
| S | Game settings |
| L | High scores |
| ? | Show rules |
| Esc | Dismiss or cancel |
| Return | Confirm a dialog |

The clock starts on your first move and pauses while a dialog is open or the window loses focus.

On normal exit, the game saves the rules, deal, moves, elapsed seconds, deck, animation and sound settings. On macOS the file is `~/Library/Application Support/Moonridge/last-game.txt`. Reopening a completed game starts a fresh deal with the same rules and appearance. Older saves use Night with animation enabled.

## High scores

Click the trophy beside the score or press **L** to see your ten best wins for **Draw One** and **Draw Three**. The other rule settings share those tables. After a win, click **High scores** to see your new entry highlighted. **Back** or **Esc** returns to the win screen or your paused deal.

Each revealed card adds 5 points and each card in a foundation is worth 10. A win earns 625 points plus 1 point for every full second left on a ten-minute target. For example, a win in 4 minutes earns 985 points. Higher scores rank first, followed by fewer moves and then faster times.

Moonridge saves qualifying wins locally in `high-scores.txt` beside the saved game. The table starts empty.

![Example high scores with the latest win highlighted](Scores.png)

## Development

Use a current stable Rust toolchain and a GPU supported by wgpu. The Mac build uses Metal. Sound is optional at runtime. The Rust source embeds both fonts and synthesizes effects locally. No network connection is needed to play.

```sh
cargo test --locked
cargo test --locked only_card_backs_shimmer -- --ignored
cargo clippy --locked --all-targets -- -D warnings
cargo run --release --locked -- --preview target/preview.png
cargo run --release --locked -- --preview target/boats.png boats
./package-macos.sh
```

The macOS script builds for the local CPU, generates the icon, and ad-hoc signs the app for local use. It does not notarize the bundle for distribution.

- `src/game.rs` contains the rules, deal generator and hint strategy.
- `src/play.rs` handles input, history, save replay, positioning and animation.
- `src/scores.rs` ranks wins and reads and writes the high score tables.
- `src/render.rs` and `src/table.wgsl` draw the extruded card meshes, lighting and shadows using an orthographic camera.
- `src/art.rs` and `src/ui.rs` draw the deck, mountain landscape and interface. The DM Sans and Libre Baskerville licenses are in `assets/`.
- `src/theme.rs` defines the palettes, corner illustrations and aces. `src/theme/scenes.rs` draws the backs and the moving layers used by the shader. The optional graphics test compares rendered frames for all 12 modes and requires GPU access.
- `src/audio.rs` generates the card and victory sounds.

The opening deal uses the seed in `play::FIRST`. The live game restores an existing save first. The preview command always shows the opening deal and accepts a mode name and additional arguments like `draw draw hint`, `modes`, `settings`, `scores` or `help` after the output path.
