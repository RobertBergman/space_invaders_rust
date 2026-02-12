# Space Invaders - Rust/OpenGL Implementation

## Overview
A classic Space Invaders clone built with Rust and OpenGL, featuring retro-style gameplay with modern rendering.

---

## Technical Stack

| Component | Technology |
|-----------|------------|
| Language | Rust (edition 2021) |
| Graphics API | OpenGL 3.3+ |
| Window Management | glfw |
| Math | glam |
| Image Loading | image crate |
| Audio (optional) | rodio |

---

## Architecture

```
src/
├── main.rs              # Entry point, game loop
├── game.rs              # Game state machine and logic
├── renderer/
│   ├── mod.rs
│   ├── shader.rs        # Shader compilation and management
│   ├── texture.rs       # Texture loading and binding
│   ├── sprite.rs        # Sprite rendering
│   └── batch.rs         # Batch rendering for performance
├── entities/
│   ├── mod.rs
│   ├── player.rs        # Player ship entity
│   ├── alien.rs         # Alien invader entities
│   ├── bullet.rs        # Projectile entities
│   └── shield.rs        # Destructible barriers
├── physics/
│   ├── mod.rs
│   └── collision.rs     # Collision detection
├── input/
│   ├── mod.rs
│   └── handler.rs       # Input processing
├── audio/
│   ├── mod.rs
│   └── manager.rs       # Sound playback
└── resources/
    └── assets.rs        # Asset loading and management
```

---

## Game Specifications

### Display
- **Resolution**: 800x600 pixels (4:3 aspect ratio)
- **Frame Rate**: 60 FPS (vsync enabled)
- **Scaling**: Pixel-perfect rendering with integer scaling

### Player
- **Lives**: 3
- **Movement Speed**: 300 pixels/second
- **Fire Rate**: 1 shot per 500ms
- **Controls**: Arrow keys or A/D for movement, Space to fire

### Aliens
- **Grid**: 11 columns x 5 rows (55 total)
- **Types**: 3 different alien types with different point values
  - Top row (type 1): 30 points
  - Middle rows (type 2): 20 points
  - Bottom rows (type 3): 10 points
- **Movement**: Horizontal sweep, drop down when hitting edges
- **Speed**: Increases as fewer aliens remain
- **Fire Rate**: Random shooting from bottom aliens

### Bullets
- **Player Bullet**: Travels upward at 600 pixels/second
- **Alien Bullet**: Travels downward at 400 pixels/second
- **Collision**: Destroys on impact with any entity or screen edge

### Shields
- **Count**: 4 shields positioned in front of player
- **Structure**: 22x16 pixel destructible blocks
- **Damage**: Each hit removes a small portion

### Scoring
- Alien destruction: 10-30 points based on type
- High score tracking (session-based)

### Game States
1. **Menu**: Title screen with "Press Space to Start"
2. **Playing**: Active gameplay
3. **Paused**: Paused state (P key)
4. **GameOver**: Display final score, option to restart

---

## Rendering Pipeline

### Coordinate System
- Origin (0,0) at center of screen
- X-axis: -400 to +400
- Y-axis: -300 to +300

### Shader Pipeline
```
Vertex Shader → Fragment Shader → Screen
     ↓               ↓
  Transform      Color/Texture
     ↓               ↓
  Position        Sampling
```

### Batch Rendering
- Group sprites by texture to minimize draw calls
- Use instanced rendering for alien grid
- Maximum batch size: 1000 sprites

---

## Asset Requirements

### Sprites (PNG format with transparency)
- `player.png`: 44x32 pixels
- `alien1.png`: 36x24 pixels (type 1 - top)
- `alien2.png`: 44x24 pixels (type 2 - middle)
- `alien3.png`: 48x24 pixels (type 3 - bottom)
- `bullet_player.png`: 4x12 pixels
- `bullet_alien.png`: 4x12 pixels
- `shield.png`: 22x16 pixels (single block)

### Sound Effects (WAV format)
- `shoot.wav`: Player firing sound
- `explosion.wav`: Alien destruction
- `invader_move.wav`: Alien step sound
- `player_death.wav`: Player hit
- `game_over.wav`: Game end jingle

---

## Dependencies (Cargo.toml)

```toml
[dependencies]
glfw = "0.58"
gl = "0.14"
glam = "0.29"
image = "0.25"
thiserror = "2.0"

[dependencies.rodio]
version = "0.20"
optional = true

[features]
default = ["audio"]
audio = ["rodio"]
```

---

## Performance Targets

| Metric | Target |
|--------|--------|
| Frame Time | < 16.67ms (60 FPS) |
| Memory Usage | < 50MB |
| Startup Time | < 1 second |
| Draw Calls | < 10 per frame |

---

## Milestone Progress

| Phase | Status | Description |
|-------|--------|-------------|
| 1. Setup | ⬜ | Project structure and dependencies |
| 2. Core Rendering | ⬜ | Window, shaders, sprites |
| 3. Player | ⬜ | Movement and shooting |
| 4. Aliens | ⬜ | Grid, movement, shooting |
| 5. Collisions | ⬜ | Hit detection |
| 6. Shields | ⬜ | Destructible barriers |
| 7. Polish | ⬜ | Scoring, UI, audio |

---

## Controls

| Key | Action |
|-----|--------|
| ← / A | Move left |
| → / D | Move right |
| Space | Fire / Start game |
| P | Pause |
| Escape | Quit |
| R | Restart (game over screen) |
