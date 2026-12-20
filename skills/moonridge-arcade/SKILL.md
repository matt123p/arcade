---
name: moonridge-arcade
description: Build, change or review games in the Moonridge Arcade Rust project. Use for new games, levels, controls, launcher integration, animation, life loss, menus, scores, music or visual consistency across the collection.
---

# Moonridge Arcade

Work in the checkout containing `src/launcher.rs`, `src/stage_ui.rs` and `src/leaderboard.rs`. Paths below are relative to that checkout. Use `README.md` and the relevant screenshots in `docs/` for the player’s view. Check current bindings and state transitions in the game module before changing them.

- For a new game or changes to the shell, audio, rendering or saves, read [Integration](references/integration.md).
- For a specific game or a design decision about controls, animation, level variety or losing a life, read the relevant section in [Game patterns](references/games.md).

## Keep navigation familiar

- Use the same gold four-square button everywhere that returns to the launcher. Call `launcher::HOME.draw(&mut c, hot)` on the HUD and `launcher::HOME.hit(p)` in the corresponding input path. It is 44 × 44 logical pixels centred at (36, 48). For an occupied corner, use one shared `HomeButton` value in a safe control area, as in Prism Break. Keep both visibility and hit testing conditional on the same state. A text label belongs in keyboard help only.
- Give a menu one obvious primary action, a short objective, controls and a useful tip. Show a hovered state and pointer cursor for real targets. Keep secondary actions visually quieter. Distinguish selected options from hover. Let the player reach the same important actions by keyboard. Use the same state transitions for keys and clicks.
- For stage games, start with `stage_ui::Hud`, `button`, `overlay`, `Style` and `Phase`. The top bar carries home, score, clickable Best, stage, lives, FX and pause. Reserve the footer for the stage name, compact hints and controls. Use the existing Ready, Playing, Paused and Over flow. In pause, Resume preserves the run and Restart replaces it. Race results, garages and card dialogs have their own flows.
- Action games generally use Space or Return to start, arrows and WASD to move, P to pause or resume, R to restart while paused, L for scores, M for effects, and Esc or F1 to leave. Respect the game-specific exceptions, especially local multiplayer and Solitaire. Keep 0, minus and plus available to the shell for music.
- Pause on focus loss, leaving play and opening a leaderboard. Clear held controls and drag targets. Reopening a game or closing a score table must never silently restart the run. Give a visible dialog first refusal on pointer and keyboard input so a click or typed initial cannot also play, restart or leave.

## Give each game a distinct world

Use the collection’s 1200 × 800 logical canvas, rounded controls, legible high-contrast numerals and restrained gold and mint accents. Reuse `canvas::Fonts` and the launcher palette. Keep the game’s own setting, silhouettes, materials and sound. Make gameplay readable at window size.

Design a few layers of motion. Use slow, sparse, themed background details behind play. Make movement, waiting, anticipation, impact and recovery readable on the actors. A visible action should explain a gameplay change. Match the release frame to the projectile, the landing to the shadow and the danger cue to the collision window. Keep a stationary player’s collision shape stable through idle poses. Vary the challenge and the scenery together across levels. Preserve a fair route through each.

## Resolve a lost life before changing scenes

Capture the cause and location at contact. Deduct one life, play one cue, stop further hits and show a short reaction in context. Use `impact::Impact<T>` or the existing game’s equivalent and `impact::duration` for timing. Advance with simulation time so pause freezes the entire sequence. Show the hazard long enough to understand the mistake. Give the last life a distinct ending. After the animation, respawn safely or enter game over once. Keep the score and cause visible until the transition. See [Game patterns](references/games.md) for working examples.

## Finish and verify

- Use `leaderboard::Board` for arcade points. Offer initials once on completion, after the final animation. Preserve established scoring and tie rules. Keep race standings and Solitaire’s two win tables separate.
- Exercise the changed state transitions with deterministic tests, including input through overlays, pause and resume, and any new collisions. Check at least two moments of a changed animation in rendered previews. Check an active screen and its menu when controls change. Use [Integration](references/integration.md) for commands.
- Update the player-facing instructions and affected screenshots when behaviour changes. Report what was verified and any remaining limits. Keep the skill’s examples aligned when a shared convention changes.
