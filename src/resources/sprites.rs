use image::{ImageBuffer, Rgba};

/// Draw a pixel-art pattern onto an image at 1:1 scale.
/// Pattern rows are in natural top-to-bottom visual order.
/// '#' = filled pixel, anything else = transparent.
fn draw_pattern(
    img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>,
    pattern: &[&str],
    color: Rgba<u8>,
    offset_x: u32,
    offset_y: u32,
) {
    for (py, row) in pattern.iter().enumerate() {
        for (px, ch) in row.chars().enumerate() {
            if ch == '#' {
                let x = offset_x + px as u32;
                let y = offset_y + py as u32;
                if x < img.width() && y < img.height() {
                    img.put_pixel(x, y, color);
                }
            }
        }
    }
}

// Original player cannon: 13 wide × 8 tall
const PLAYER_PATTERN: &[&str] = &[
    "......#......",
    "......#......",
    "......#......",
    "..#########..",
    "..#########..",
    ".###########.",
    "#############",
    "#############",
];

pub fn create_player_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(13, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, PLAYER_PATTERN, Rgba([0, 255, 0, 255]), 0, 0);
    img
}

// Squid (Type1, 30pts, top row): 8 wide × 8 tall
// From original Taito ROM at $1C00
const SQUID_PATTERN: &[&str] = &[
    "...##...",
    "..####..",
    ".######.",
    "##.##.##",
    "########",
    "..#..#..",
    ".#.##.#.",
    "#.#..#.#",
];

pub fn create_alien1_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, SQUID_PATTERN, Rgba([255, 100, 100, 255]), 0, 0);
    img
}

// Crab (Type2, 20pts, middle rows): 11 wide × 8 tall
const CRAB_PATTERN: &[&str] = &[
    "..#.....#..",
    "...#...#...",
    "..#######..",
    ".##.###.##.",
    "###########",
    "#.#######.#",
    "#.#.....#.#",
    "...##.##...",
];

pub fn create_alien2_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(11, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, CRAB_PATTERN, Rgba([100, 255, 100, 255]), 0, 0);
    img
}

// Octopus (Type3, 10pts, bottom rows): 12 wide × 8 tall
const OCTOPUS_PATTERN: &[&str] = &[
    "....####....",
    ".##########.",
    "############",
    "###..##..###",
    "############",
    "..###..###..",
    ".##..##..##.",
    "##........##",
];

pub fn create_alien3_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(12, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, OCTOPUS_PATTERN, Rgba([100, 100, 255, 255]), 0, 0);
    img
}

// Squid frame 2: legs pull inward
const SQUID_PATTERN_F2: &[&str] = &[
    "...##...",
    "..####..",
    ".######.",
    "##.##.##",
    "########",
    "#.#..#.#",
    ".#....#.",
    ".#....#.",
];

pub fn create_alien1_sprite_f2() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(8, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, SQUID_PATTERN_F2, Rgba([255, 100, 100, 255]), 0, 0);
    img
}

// Crab frame 2: arms flip down
const CRAB_PATTERN_F2: &[&str] = &[
    "..#.....#..",
    "#..#...#..#",
    "#.#######.#",
    "###.###.###",
    "###########",
    ".#########.",
    "..#.....#..",
    ".#.......#.",
];

pub fn create_alien2_sprite_f2() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(11, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, CRAB_PATTERN_F2, Rgba([100, 255, 100, 255]), 0, 0);
    img
}

// Octopus frame 2: tentacles alternate
const OCTOPUS_PATTERN_F2: &[&str] = &[
    "....####....",
    ".##########.",
    "############",
    "###..##..###",
    "############",
    "..#.#..#.#..",
    ".#.#.##.#.#.",
    "#.#......#.#",
];

pub fn create_alien3_sprite_f2() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(12, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, OCTOPUS_PATTERN_F2, Rgba([100, 100, 255, 255]), 0, 0);
    img
}

// Explosion: 13×8 white starburst
const EXPLOSION_PATTERN: &[&str] = &[
    ".#...#...#..",
    "..#..#..#...",
    "...#####....",
    "..#.###.#...",
    "#####.#####.",
    "..#.###.#...",
    "..#..#.#....",
    ".#..#...#...",
];

pub fn create_explosion_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img = ImageBuffer::from_pixel(13, 8, Rgba([0, 0, 0, 0]));
    draw_pattern(&mut img, EXPLOSION_PATTERN, Rgba([255, 255, 255, 255]), 0, 0);
    img
}

// Player bullet: 1 wide × 4 tall (original arcade: 1×4)
pub fn create_bullet_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    ImageBuffer::from_pixel(1, 4, Rgba([255, 255, 255, 255]))
}

// Shield block: 1×1 green pixel (each destructible block renders as one scaled pixel)
pub fn create_shield_sprite() -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    ImageBuffer::from_pixel(1, 1, Rgba([0, 255, 0, 255]))
}
