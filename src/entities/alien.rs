use glam::Vec2;

const PIXEL_SCALE: f32 = crate::PIXEL_SCALE;

// Original alien cell: 16×16 pixels
const CELL_SIZE: f32 = 16.0;

// Original sprite widths (pixels)
const SQUID_WIDTH: f32 = 8.0;
const CRAB_WIDTH: f32 = 11.0;
const OCTOPUS_WIDTH: f32 = 12.0;
const ALIEN_HEIGHT: f32 = 8.0;

// Movement: 2px horizontal step, 8px vertical drop (original pixels)
const MOVE_STEP: f32 = 2.0;
const DROP_STEP: f32 = 8.0;

#[derive(Clone, Copy, PartialEq)]
pub enum AlienType {
    Type1,
    Type2,
    Type3,
}

impl AlienType {
    pub fn points(&self) -> u32 {
        match self {
            AlienType::Type1 => 30,
            AlienType::Type2 => 20,
            AlienType::Type3 => 10,
        }
    }
}

pub struct Alien {
    pub position: Vec2,
    pub alien_type: AlienType,
    pub alive: bool,
    pub dying: bool,
    death_timer: f32,
}

const DEATH_DURATION: f32 = 0.3;

impl Alien {
    pub fn new(x: f32, y: f32, alien_type: AlienType) -> Self {
        Self {
            position: Vec2::new(x, y),
            alien_type,
            alive: true,
            dying: false,
            death_timer: 0.0,
        }
    }

    pub fn kill(&mut self) {
        self.alive = false;
        self.dying = true;
        self.death_timer = DEATH_DURATION;
    }

    pub fn width(&self) -> f32 {
        match self.alien_type {
            AlienType::Type1 => SQUID_WIDTH * PIXEL_SCALE,
            AlienType::Type2 => CRAB_WIDTH * PIXEL_SCALE,
            AlienType::Type3 => OCTOPUS_WIDTH * PIXEL_SCALE,
        }
    }

    pub fn height(&self) -> f32 {
        ALIEN_HEIGHT * PIXEL_SCALE
    }
}

pub struct AlienGrid {
    aliens: Vec<Alien>,
    direction: f32,
    speed: f32,
    move_timer: f32,
    move_interval: f32,
    base_interval: f32,
    animation_frame: u8,
    step_index: u8,
}

impl AlienGrid {
    const COLS: usize = 11;
    const ROWS: usize = 5;
    const SPACING_X: f32 = CELL_SIZE * PIXEL_SCALE;
    const SPACING_Y: f32 = CELL_SIZE * PIXEL_SCALE;

    pub fn new(screen_width: f32) -> Self {
        let mut aliens = Vec::with_capacity(Self::COLS * Self::ROWS);

        let grid_width = (Self::COLS as f32 - 1.0) * Self::SPACING_X;
        let start_x = (screen_width - grid_width) / 2.0;
        let start_y = 500.0;

        for row in 0..Self::ROWS {
            let alien_type = match row {
                0 => AlienType::Type1,
                1 | 2 => AlienType::Type2,
                _ => AlienType::Type3,
            };

            for col in 0..Self::COLS {
                let x = start_x + col as f32 * Self::SPACING_X;
                let y = start_y - row as f32 * Self::SPACING_Y;
                aliens.push(Alien::new(x, y, alien_type));
            }
        }

        Self {
            aliens,
            direction: 1.0,
            speed: MOVE_STEP * PIXEL_SCALE,
            move_timer: 0.0,
            move_interval: 0.5,
            base_interval: 0.5,
            animation_frame: 0,
            step_index: 0,
        }
    }

    /// Returns `true` if a step occurred this frame (for triggering step sound).
    pub fn update(&mut self, delta_time: f32, screen_width: f32) -> bool {
        // Tick death timers
        for alien in &mut self.aliens {
            if alien.dying {
                alien.death_timer -= delta_time;
                if alien.death_timer <= 0.0 {
                    alien.dying = false;
                }
            }
        }

        self.move_timer += delta_time;

        if self.move_timer >= self.move_interval {
            self.move_timer = 0.0;
            self.move_aliens(screen_width);
            return true;
        }

        false
    }

    pub fn animation_frame(&self) -> u8 {
        self.animation_frame
    }

    pub fn step_index(&self) -> u8 {
        self.step_index
    }

    fn move_aliens(&mut self, screen_width: f32) {
        self.animation_frame ^= 1;
        self.step_index = (self.step_index + 1) % 4;
        let mut hit_edge = false;
        let margin = 10.0;

        for alien in &self.aliens {
            if !alien.alive {
                continue;
            }

            let next_x = alien.position.x + self.speed * self.direction;
            if next_x < margin || next_x + alien.width() > screen_width - margin {
                hit_edge = true;
                break;
            }
        }

        if hit_edge {
            self.direction *= -1.0;
            for alien in &mut self.aliens {
                alien.position.y -= DROP_STEP * PIXEL_SCALE;
            }
        } else {
            for alien in &mut self.aliens {
                alien.position.x += self.speed * self.direction;
            }
        }

        let alive_count = self.aliens.iter().filter(|a| a.alive).count();
        self.move_interval = self.base_interval * (alive_count as f32 / 55.0).max(0.1);
    }

    pub fn aliens(&self) -> &[Alien] {
        &self.aliens
    }

    pub fn aliens_mut(&mut self) -> &mut [Alien] {
        &mut self.aliens
    }

    pub fn alive_count(&self) -> usize {
        self.aliens.iter().filter(|a| a.alive).count()
    }

    pub fn get_bottom_alien(&self, col: usize) -> Option<&Alien> {
        (0..Self::ROWS)
            .rev()
            .map(|row| &self.aliens[row * Self::COLS + col])
            .find(|alien| alien.alive)
    }
}
