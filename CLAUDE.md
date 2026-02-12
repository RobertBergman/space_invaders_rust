# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run Commands

- `cargo build` — Build debug
- `cargo build --release` — Build release
- `cargo run` — Build and run the game
- `cargo run --no-default-features` — Run without audio (rodio)
- `cargo clippy` — Lint
- `cargo test` — Run tests (none exist yet)

## Architecture

Rust/OpenGL Space Invaders clone. 800x600 window, OpenGL 3.3 Core, GLFW windowing.

### Module Layout

- **`main.rs`** — Entry point, GLFW setup, game loop, and the `Game` struct (state machine, update logic, collision detection, rendering dispatch). `Game` owns all game state and is the central orchestrator.
- **`renderer/`** — OpenGL sprite renderer. Single shader program with orthographic projection. `Renderer` draws textured quads via `draw_sprite` and bitmap text via `draw_text`. `Shader` wraps program compilation and uniform setting. `Texture` wraps GL texture objects.
- **`entities/`** — Game entities. `Player` (movement, fire cooldown), `AlienGrid` (11x5 grid, step-based movement that speeds up as aliens die), `Shields` (pixel-level destructible barriers), `Bullet` (defined in `mod.rs`).
- **`resources/`** — All assets are generated programmatically in code (no external files). `sprites.rs` creates pixel-art `ImageBuffer`s. `font.rs` creates a bitmap font texture from hardcoded 8x8 glyph bitmaps. `Assets` aggregates all textures and the font.
- **`audio/`**, **`input/`**, **`physics/`** — Empty placeholder modules.

### Key Design Decisions

- **No external asset files** — All sprites and fonts are built in code via the `image` crate, then uploaded as GL textures. No asset directory or file loading.
- **Coordinate system** — Origin at bottom-left (0,0), Y-up. Orthographic projection from (0,0) to (800,600).
- **Game state machine** — `GameState` enum: `Menu`, `Playing`, `Paused`, `GameOver`. State transitions happen in `Game::update`.
- **Collision detection** — Simple AABB via `Rect::intersects` in `main.rs`. Shield collision is pixel-level block destruction in `shield.rs`.
- **Alien movement** — Step-based (not continuous). `move_interval` decreases as aliens die, creating the classic speed-up effect.
- **Audio is optional** — Gated behind the `audio` cargo feature (default on), depends on `rodio`. Module is currently empty.
