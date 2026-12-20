use macroquad::prelude::*;

use crate::{assets::GameTextures, game::Game};

mod aldi;
#[path = "draw/aldi.rs"]
mod aldi_draw;
mod assets;
mod audio;
mod draw;
mod entities;
mod events;
mod game;
mod input;
mod levels;
mod menu;
mod minigames;
mod power_ups;
mod screens;
mod settings;
mod state;
mod system;
mod world;

pub const BLOCKS_W: usize = 10;
pub const BLOCKS_H: usize = 10;

// we'll use this to scale the entire game
pub const WORLD_W: f32 = 500.0;
pub const WORLD_H: f32 = 500.0;
pub const PADDLE_MOVE_DELTA: f32 = WORLD_W * 0.01;
pub const KEYBOARD_PADDLE_STEP: f32 = PADDLE_MOVE_DELTA * 1.15;

const BALL_SPEED_MULTIPLIER: f32 = 1.07;

#[cfg(target_arch = "wasm32")]
fn touch_layout() -> bool {
    unsafe extern "C" {
        fn seppong_touch_layout() -> i32;
    }
    // Both web hosts supply this no-argument Miniquad import.
    unsafe { seppong_touch_layout() != 0 }
}

#[cfg(not(target_arch = "wasm32"))]
fn touch_layout() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[macroquad::main("Seppong")]
async fn main() {
    // Avoid replaying the same item drops and hidden roles on every launch.
    macroquad::rand::srand((macroquad::miniquad::date::now() * 1_000_000.) as u64);
    let mut game = Game::new(GameTextures::load().await);

    loop {
        clear_background(BLACK);

        game.update();
        game.draw();

        next_frame().await
    }
}
