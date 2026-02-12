use glam::Vec2;

const PIXEL_SCALE: f32 = crate::PIXEL_SCALE;

// Original arcade bunker: 22×16 pixels
// Rounded top corners, solid middle, arch cutout at bottom
const BUNKER_PATTERN: &[&str] = &[
    "...################...",
    "..##################..",
    ".####################.",
    "######################",
    "######################",
    "######################",
    "######################",
    "######################",
    "######################",
    "######################",
    "######################",
    "######################",
    "########......########",
    "#######........#######",
    "######..........######",
    "######..........######",
];

pub struct Shield {
    pub position: Vec2,
    blocks: Vec<ShieldBlock>,
}

struct ShieldBlock {
    offset_x: i32,
    offset_y: i32,
    alive: bool,
}

impl Shield {
    pub fn new(x: f32, y: f32) -> Self {
        let mut blocks = Vec::new();

        for (dy, row) in BUNKER_PATTERN.iter().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                if ch == '#' {
                    blocks.push(ShieldBlock {
                        offset_x: dx as i32,
                        offset_y: dy as i32,
                        alive: true,
                    });
                }
            }
        }

        Self {
            position: Vec2::new(x, y),
            blocks,
        }
    }

    pub fn check_hit(
        &mut self,
        bullet_x: f32,
        bullet_y: f32,
        bullet_w: f32,
        bullet_h: f32,
    ) -> bool {
        for block in &mut self.blocks {
            if !block.alive {
                continue;
            }

            let bx = self.position.x + block.offset_x as f32 * PIXEL_SCALE;
            let by = self.position.y + block.offset_y as f32 * PIXEL_SCALE;
            let bs = PIXEL_SCALE;

            if bullet_x < bx + bs
                && bullet_x + bullet_w > bx
                && bullet_y < by + bs
                && bullet_y + bullet_h > by
            {
                block.alive = false;
                return true;
            }
        }
        false
    }

    pub fn blocks(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.blocks
            .iter()
            .filter(|b| b.alive)
            .map(|b| (b.offset_x, b.offset_y))
    }
}

pub struct Shields {
    shields: Vec<Shield>,
}

impl Shields {
    pub fn new(screen_width: f32) -> Self {
        let spacing = screen_width / 5.0;
        let shield_width = 22.0 * PIXEL_SCALE;

        let shields = (0..4)
            .map(|i| {
                let x = spacing * (i as f32 + 1.0) - shield_width / 2.0;
                Shield::new(x, 140.0)
            })
            .collect();

        Self { shields }
    }

    pub fn check_hit(
        &mut self,
        bullet_x: f32,
        bullet_y: f32,
        bullet_w: f32,
        bullet_h: f32,
    ) -> bool {
        for shield in &mut self.shields {
            if shield.check_hit(bullet_x, bullet_y, bullet_w, bullet_h) {
                return true;
            }
        }
        false
    }

    pub fn shields(&self) -> &[Shield] {
        &self.shields
    }
}
