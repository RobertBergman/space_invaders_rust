mod audio;
mod entities;
mod input;
mod physics;
mod renderer;
mod resources;

use std::collections::HashSet;

use audio::AudioManager;
use entities::{AlienGrid, AlienType, Bullet, Player, Shields};
use glfw::{Action, Context, Key, OpenGlProfileHint, WindowHint};
use renderer::Renderer;
use resources::Assets;

pub(crate) const PIXEL_SCALE: f32 = 3.0;
const SCREEN_WIDTH: u32 = 800;
const SCREEN_HEIGHT: u32 = 600;

fn main() {
    let mut glfw = glfw::init(glfw::fail_on_errors).expect("Failed to initialize GLFW");

    glfw.window_hint(WindowHint::ContextVersion(3, 3));
    glfw.window_hint(WindowHint::OpenGlProfile(OpenGlProfileHint::Core));
    glfw.window_hint(WindowHint::Resizable(false));

    let (mut window, events) = glfw
        .create_window(
            SCREEN_WIDTH,
            SCREEN_HEIGHT,
            "Space Invaders",
            glfw::WindowMode::Windowed,
        )
        .expect("Failed to create GLFW window");

    window.set_key_polling(true);
    window.make_current();
    glfw.set_swap_interval(glfw::SwapInterval::Sync(1));

    gl::load_with(|symbol| window.get_proc_address(symbol) as *const _);

    let renderer = Renderer::new(SCREEN_WIDTH, SCREEN_HEIGHT);
    let assets = Assets::new();
    let mut game = Game::new(assets);

    let mut last_time = glfw.get_time();
    let mut keys_pressed = HashSet::new();
    let mut keys_just_pressed = HashSet::new();

    while !window.should_close() {
        let current_time = glfw.get_time();
        let delta_time = current_time - last_time;
        last_time = current_time;

        keys_just_pressed.clear();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(key, _, Action::Press, _) => {
                    keys_pressed.insert(key);
                    keys_just_pressed.insert(key);
                    if key == Key::Escape {
                        window.set_should_close(true);
                    }
                }
                glfw::WindowEvent::Key(key, _, Action::Release, _) => {
                    keys_pressed.remove(&key);
                }
                _ => {}
            }
        }

        game.update(delta_time as f32, &keys_pressed, &keys_just_pressed);
        game.render(&renderer);

        window.swap_buffers();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GameState {
    Menu,
    Playing,
    Paused,
    GameOver,
}

struct Game {
    state: GameState,
    player: Player,
    aliens: AlienGrid,
    shields: Shields,
    bullets: Vec<Bullet>,
    assets: Assets,
    audio: Option<AudioManager>,
    alien_fire_timer: f32,
    high_score: u32,
    game_over_sound_played: bool,
}

impl Game {
    fn new(assets: Assets) -> Self {
        Self {
            state: GameState::Menu,
            player: Player::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32),
            aliens: AlienGrid::new(SCREEN_WIDTH as f32),
            shields: Shields::new(SCREEN_WIDTH as f32),
            bullets: Vec::new(),
            assets,
            audio: AudioManager::new(),
            alien_fire_timer: 0.0,
            high_score: 0,
            game_over_sound_played: false,
        }
    }

    fn reset(&mut self) {
        self.player = Player::new(SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
        self.aliens = AlienGrid::new(SCREEN_WIDTH as f32);
        self.shields = Shields::new(SCREEN_WIDTH as f32);
        self.bullets.clear();
        self.alien_fire_timer = 0.0;
        self.game_over_sound_played = false;
    }

    fn update(
        &mut self,
        delta_time: f32,
        keys_pressed: &HashSet<Key>,
        keys_just_pressed: &HashSet<Key>,
    ) {
        match self.state {
            GameState::Menu => {
                if keys_just_pressed.contains(&Key::Space) {
                    self.reset();
                    self.state = GameState::Playing;
                }
            }
            GameState::Playing => {
                if keys_just_pressed.contains(&Key::P) {
                    self.state = GameState::Paused;
                } else {
                    self.update_playing(delta_time, keys_pressed, keys_just_pressed);
                }
            }
            GameState::Paused => {
                if keys_just_pressed.contains(&Key::P) {
                    self.state = GameState::Playing;
                }
            }
            GameState::GameOver => {
                if keys_just_pressed.contains(&Key::R) || keys_just_pressed.contains(&Key::Space) {
                    self.reset();
                    self.state = GameState::Playing;
                }
            }
        }
    }

    fn update_playing(
        &mut self,
        delta_time: f32,
        keys_pressed: &HashSet<Key>,
        keys_just_pressed: &HashSet<Key>,
    ) {
        self.player.update(delta_time, keys_pressed);

        if keys_just_pressed.contains(&Key::Space) && self.player.can_fire() {
            let bullet_x = self.player.position.x + self.player.width() / 2.0 - PIXEL_SCALE / 2.0;
            let bullet_y = self.player.position.y + self.player.height();
            self.bullets.push(Bullet::new_player(bullet_x, bullet_y));
            self.player.fire();
            if let Some(audio) = &self.audio {
                audio.play_shoot();
            }
        }

        let stepped = self.aliens.update(delta_time, SCREEN_WIDTH as f32);
        if stepped {
            if let Some(audio) = &self.audio {
                audio.play_step(self.aliens.step_index());
            }
        }

        self.alien_fire_timer += delta_time;
        if self.alien_fire_timer >= 1.5 {
            self.alien_fire_timer = 0.0;
            self.alien_shoot();
        }

        for bullet in &mut self.bullets {
            bullet.update(delta_time, SCREEN_HEIGHT as f32);
        }

        self.check_collisions();
        self.bullets.retain(|b| b.active);

        if self.player.lives == 0 {
            self.high_score = self.high_score.max(self.player.score);
            self.enter_game_over();
        }

        if self.aliens.alive_count() == 0 {
            self.high_score = self.high_score.max(self.player.score);
            self.enter_game_over();
        }

        for alien in self.aliens.aliens() {
            if alien.alive && alien.position.y <= 80.0 {
                self.high_score = self.high_score.max(self.player.score);
                self.enter_game_over();
                break;
            }
        }
    }

    fn alien_shoot(&mut self) {
        let mut cols_with_aliens: Vec<usize> = Vec::new();
        for col in 0..11 {
            if self.aliens.get_bottom_alien(col).is_some() {
                cols_with_aliens.push(col);
            }
        }

        if !cols_with_aliens.is_empty() {
            use rand::Rng;
            let col = cols_with_aliens[rand::thread_rng().gen_range(0..cols_with_aliens.len())];
            if let Some(alien) = self.aliens.get_bottom_alien(col) {
                let bullet_x = alien.position.x + alien.width() / 2.0 - PIXEL_SCALE / 2.0;
                let bullet_y = alien.position.y;
                self.bullets.push(Bullet::new_alien(bullet_x, bullet_y));
            }
        }
    }

    fn check_collisions(&mut self) {
        let player_rect = Rect::new(
            self.player.position.x,
            self.player.position.y,
            self.player.width(),
            self.player.height(),
        );

        for bullet in &mut self.bullets {
            if !bullet.active {
                continue;
            }

            if self.shields.check_hit(
                bullet.position.x,
                bullet.position.y,
                bullet.width(),
                bullet.height(),
            ) {
                bullet.active = false;
                continue;
            }

            let bullet_rect = Rect::new(
                bullet.position.x,
                bullet.position.y,
                bullet.width(),
                bullet.height(),
            );

            if bullet.is_player {
                for alien in self.aliens.aliens_mut() {
                    if !alien.alive {
                        continue;
                    }

                    let alien_rect = Rect::new(
                        alien.position.x,
                        alien.position.y,
                        alien.width(),
                        alien.height(),
                    );

                    if bullet_rect.intersects(&alien_rect) {
                        alien.kill();
                        bullet.active = false;
                        self.player.score += alien.alien_type.points();
                        if let Some(audio) = &self.audio {
                            audio.play_explosion();
                        }
                        break;
                    }
                }
            } else if bullet_rect.intersects(&player_rect) {
                bullet.active = false;
                self.player.lives = self.player.lives.saturating_sub(1);
                if let Some(audio) = &self.audio {
                    audio.play_player_death();
                }
            }
        }
    }

    fn enter_game_over(&mut self) {
        self.state = GameState::GameOver;
        if !self.game_over_sound_played {
            self.game_over_sound_played = true;
            if let Some(audio) = &self.audio {
                audio.play_game_over();
            }
        }
    }

    fn render(&self, renderer: &Renderer) {
        renderer.clear();

        match self.state {
            GameState::Menu => self.render_menu(renderer),
            GameState::Playing => self.render_playing(renderer),
            GameState::Paused => {
                self.render_playing(renderer);
                self.render_paused(renderer);
            }
            GameState::GameOver => self.render_game_over(renderer),
        }
    }

    fn render_menu(&self, renderer: &Renderer) {
        let title = "SPACE INVADERS";
        let title_width = title.len() as f32 * 8.0 * 4.0;
        let title_x = (SCREEN_WIDTH as f32 - title_width) / 2.0;
        renderer.draw_text(&self.assets.font, title, title_x, 400.0, 4.0);

        let start = "PRESS SPACE TO START";
        let start_width = start.len() as f32 * 8.0 * 2.0;
        let start_x = (SCREEN_WIDTH as f32 - start_width) / 2.0;
        renderer.draw_text(&self.assets.font, start, start_x, 300.0, 2.0);

        let controls = "ARROWS OR WASD TO MOVE";
        let controls_width = controls.len() as f32 * 8.0 * 2.0;
        let controls_x = (SCREEN_WIDTH as f32 - controls_width) / 2.0;
        renderer.draw_text(&self.assets.font, controls, controls_x, 200.0, 2.0);

        let fire = "SPACE TO FIRE";
        let fire_width = fire.len() as f32 * 8.0 * 2.0;
        let fire_x = (SCREEN_WIDTH as f32 - fire_width) / 2.0;
        renderer.draw_text(&self.assets.font, fire, fire_x, 160.0, 2.0);
    }

    fn render_paused(&self, renderer: &Renderer) {
        let paused = "PAUSED";
        let paused_width = paused.len() as f32 * 8.0 * 4.0;
        let paused_x = (SCREEN_WIDTH as f32 - paused_width) / 2.0;
        renderer.draw_text(&self.assets.font, paused, paused_x, 350.0, 4.0);

        let resume = "PRESS P TO RESUME";
        let resume_width = resume.len() as f32 * 8.0 * 2.0;
        let resume_x = (SCREEN_WIDTH as f32 - resume_width) / 2.0;
        renderer.draw_text(&self.assets.font, resume, resume_x, 280.0, 2.0);
    }

    fn render_playing(&self, renderer: &Renderer) {
        let score_text = format!("SCORE: {}", self.player.score);
        renderer.draw_text(
            &self.assets.font,
            &score_text,
            10.0,
            SCREEN_HEIGHT as f32 - 30.0,
            2.0,
        );

        let lives_text = format!("LIVES: {}", self.player.lives);
        let lives_width = lives_text.len() as f32 * 8.0 * 2.0;
        renderer.draw_text(
            &self.assets.font,
            &lives_text,
            SCREEN_WIDTH as f32 - lives_width - 10.0,
            SCREEN_HEIGHT as f32 - 30.0,
            2.0,
        );

        for shield in self.shields.shields() {
            for (bx, by) in shield.blocks() {
                renderer.draw_sprite(
                    &self.assets.shield,
                    shield.position.x + bx as f32 * PIXEL_SCALE,
                    shield.position.y + by as f32 * PIXEL_SCALE,
                    PIXEL_SCALE,
                );
            }
        }

        renderer.draw_sprite(
            &self.assets.player,
            self.player.position.x,
            self.player.position.y,
            PIXEL_SCALE,
        );

        let anim_frame = self.aliens.animation_frame();
        for alien in self.aliens.aliens() {
            if alien.dying {
                renderer.draw_sprite(
                    &self.assets.explosion,
                    alien.position.x,
                    alien.position.y,
                    PIXEL_SCALE,
                );
                continue;
            }

            if !alien.alive {
                continue;
            }

            let texture = match (alien.alien_type, anim_frame) {
                (AlienType::Type1, 0) => &self.assets.alien1,
                (AlienType::Type1, _) => &self.assets.alien1_f2,
                (AlienType::Type2, 0) => &self.assets.alien2,
                (AlienType::Type2, _) => &self.assets.alien2_f2,
                (AlienType::Type3, 0) => &self.assets.alien3,
                (AlienType::Type3, _) => &self.assets.alien3_f2,
            };

            renderer.draw_sprite(texture, alien.position.x, alien.position.y, PIXEL_SCALE);
        }

        for bullet in &self.bullets {
            renderer.draw_sprite(
                &self.assets.bullet,
                bullet.position.x,
                bullet.position.y,
                PIXEL_SCALE,
            );
        }
    }

    fn render_game_over(&self, renderer: &Renderer) {
        let over = "GAME OVER";
        let over_width = over.len() as f32 * 8.0 * 4.0;
        let over_x = (SCREEN_WIDTH as f32 - over_width) / 2.0;
        renderer.draw_text(&self.assets.font, over, over_x, 400.0, 4.0);

        let score_text = format!("SCORE: {}", self.player.score);
        let score_width = score_text.len() as f32 * 8.0 * 2.0;
        let score_x = (SCREEN_WIDTH as f32 - score_width) / 2.0;
        renderer.draw_text(&self.assets.font, &score_text, score_x, 320.0, 2.0);

        let high_text = format!("HIGH SCORE: {}", self.high_score);
        let high_width = high_text.len() as f32 * 8.0 * 2.0;
        let high_x = (SCREEN_WIDTH as f32 - high_width) / 2.0;
        renderer.draw_text(&self.assets.font, &high_text, high_x, 280.0, 2.0);

        let restart = "PRESS SPACE OR R TO RESTART";
        let restart_width = restart.len() as f32 * 8.0 * 2.0;
        let restart_x = (SCREEN_WIDTH as f32 - restart_width) / 2.0;
        renderer.draw_text(&self.assets.font, restart, restart_x, 200.0, 2.0);
    }
}

struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}
