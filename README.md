# Space Invaders

A faithful Space Invaders arcade clone built from scratch in Rust with raw OpenGL rendering. Every sprite, font glyph, and sound effect is generated programmatically — no external asset files.

## Features

- **Authentic gameplay** — 11x5 alien grid with step-based movement that speeds up as aliens are destroyed
- **Two-frame animation** — Aliens toggle between classic Taito frame-1/frame-2 poses on each step
- **Explosion effects** — White starburst sprite on alien death with brief display timer
- **Destructible shields** — 4 pixel-level barriers that erode from both player and alien fire
- **Synthesized audio** — 5 procedural sound effects (shoot, explosion, 4-note march, player death, game over melody) via sine wave synthesis
- **No external assets** — All sprites, bitmap font, and sounds are built in code at startup

## Requirements

- Rust 1.70+
- OpenGL 3.3 capable GPU
- System audio output (for sound effects)

## Build & Run

```
cargo run
```

Build without audio (removes rodio dependency):

```
cargo run --no-default-features
```

Release build:

```
cargo run --release
```

## Controls

| Key | Action |
|-----|--------|
| Arrow keys / A, D | Move left/right |
| Space | Fire / Start game |
| P | Pause / Unpause |
| R | Restart (game over screen) |
| Escape | Quit |

## Scoring

| Alien | Points |
|-------|--------|
| Squid (top row) | 30 |
| Crab (middle rows) | 20 |
| Octopus (bottom rows) | 10 |

## Architecture

```
src/
  main.rs           Game loop, state machine, collision detection
  renderer/         OpenGL sprite renderer with orthographic projection
  entities/         Player, AlienGrid, Shields, Bullet
  resources/        Programmatic sprite + bitmap font generation
  audio/            Synthesized sound effects (feature-gated on rodio)
```

All rendering uses a single shader program drawing textured quads. The coordinate system has origin at bottom-left (0,0) with Y-up, projected orthographically to an 800x600 window.

## Dependencies

| Crate | Purpose |
|-------|---------|
| glfw | Window management and input |
| gl | OpenGL bindings |
| glam | Vector math |
| image | Pixel buffer for sprite generation |
| rodio (optional) | Audio output for synthesized sounds |
| rand | Random alien firing |

## License

MIT
