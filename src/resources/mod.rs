mod font;
mod sprites;

use crate::renderer::Texture;

fn img_to_texture(img: image::ImageBuffer<image::Rgba<u8>, Vec<u8>>) -> Texture {
    let flipped = image::imageops::flip_vertical(&img);
    Texture::new(flipped.width(), flipped.height(), flipped.as_raw())
}

pub use font::Font;

pub struct Assets {
    pub player: Texture,
    pub alien1: Texture,
    pub alien2: Texture,
    pub alien3: Texture,
    pub alien1_f2: Texture,
    pub alien2_f2: Texture,
    pub alien3_f2: Texture,
    pub explosion: Texture,
    pub bullet: Texture,
    pub shield: Texture,
    pub font: Font,
}

impl Assets {
    pub fn new() -> Self {
        Self {
            player: img_to_texture(sprites::create_player_sprite()),
            alien1: img_to_texture(sprites::create_alien1_sprite()),
            alien2: img_to_texture(sprites::create_alien2_sprite()),
            alien3: img_to_texture(sprites::create_alien3_sprite()),
            alien1_f2: img_to_texture(sprites::create_alien1_sprite_f2()),
            alien2_f2: img_to_texture(sprites::create_alien2_sprite_f2()),
            alien3_f2: img_to_texture(sprites::create_alien3_sprite_f2()),
            explosion: img_to_texture(sprites::create_explosion_sprite()),
            bullet: img_to_texture(sprites::create_bullet_sprite()),
            shield: img_to_texture(sprites::create_shield_sprite()),
            font: Font::new(),
        }
    }
}
