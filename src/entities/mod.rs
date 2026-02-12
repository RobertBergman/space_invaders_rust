mod alien;
mod player;
mod shield;

pub use alien::{AlienGrid, AlienType};
pub use player::Player;
pub use shield::Shields;

use glam::Vec2;

const PIXEL_SCALE: f32 = crate::PIXEL_SCALE;

// Original bullet: 1×4 pixels
const ORIG_BULLET_W: f32 = 1.0;
const ORIG_BULLET_H: f32 = 4.0;

pub struct Bullet {
    pub position: Vec2,
    pub velocity: Vec2,
    pub is_player: bool,
    pub active: bool,
}

impl Bullet {
    pub fn new_player(x: f32, y: f32) -> Self {
        Self {
            position: Vec2::new(x, y),
            velocity: Vec2::new(0.0, 600.0),
            is_player: true,
            active: true,
        }
    }

    pub fn new_alien(x: f32, y: f32) -> Self {
        Self {
            position: Vec2::new(x, y),
            velocity: Vec2::new(0.0, -400.0),
            is_player: false,
            active: true,
        }
    }

    pub fn update(&mut self, delta_time: f32, screen_height: f32) {
        if !self.active {
            return;
        }

        self.position += self.velocity * delta_time;

        if self.position.y < 0.0 || self.position.y > screen_height {
            self.active = false;
        }
    }

    pub fn width(&self) -> f32 {
        ORIG_BULLET_W * PIXEL_SCALE
    }
    pub fn height(&self) -> f32 {
        ORIG_BULLET_H * PIXEL_SCALE
    }
}
