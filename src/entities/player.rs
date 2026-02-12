use glam::Vec2;
use glfw::Key;

const PIXEL_SCALE: f32 = crate::PIXEL_SCALE;
const PLAYER_SPEED: f32 = 300.0;
const FIRE_COOLDOWN: f32 = 0.5;

// Original arcade: 13×8 pixels
const ORIG_WIDTH: f32 = 13.0;
const ORIG_HEIGHT: f32 = 8.0;

pub struct Player {
    pub position: Vec2,
    pub lives: u32,
    pub score: u32,
    fire_cooldown: f32,
    screen_width: f32,
}

impl Player {
    pub fn new(screen_width: f32, _screen_height: f32) -> Self {
        let width = ORIG_WIDTH * PIXEL_SCALE;
        Self {
            position: Vec2::new(screen_width / 2.0 - width / 2.0, 60.0),
            lives: 3,
            score: 0,
            fire_cooldown: 0.0,
            screen_width,
        }
    }

    pub fn update(&mut self, delta_time: f32, keys: &std::collections::HashSet<Key>) {
        if keys.contains(&Key::Left) || keys.contains(&Key::A) {
            self.position.x -= PLAYER_SPEED * delta_time;
        }
        if keys.contains(&Key::Right) || keys.contains(&Key::D) {
            self.position.x += PLAYER_SPEED * delta_time;
        }

        self.position.x = self.position.x.clamp(0.0, self.screen_width - self.width());

        self.fire_cooldown = (self.fire_cooldown - delta_time).max(0.0);
    }

    pub fn can_fire(&self) -> bool {
        self.fire_cooldown <= 0.0
    }

    pub fn fire(&mut self) {
        self.fire_cooldown = FIRE_COOLDOWN;
    }

    pub fn width(&self) -> f32 {
        ORIG_WIDTH * PIXEL_SCALE
    }

    pub fn height(&self) -> f32 {
        ORIG_HEIGHT * PIXEL_SCALE
    }
}
