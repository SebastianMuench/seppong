use super::arcade::{INK, label, pixel_title};
use crate::{
    entities::BlockCoordinates,
    power_ups::sauna::{RADIUS, Sauna},
    settings::Language,
};
use macroquad::prelude::*;

const WATER: Color = color_u8!(39, 233, 255, 255);
const BLUE: Color = color_u8!(11, 48, 113, 255);

pub fn face(brick: BlockCoordinates, eyes: &Texture2D, time: f32, aspect: f32) {
    // Leave room for durability marks below and the moving sweat bead on either side.
    let center = brick.x + brick.width * 0.5;
    let height = brick.height - 12.;
    let width = (height * eyes.width() / eyes.height() / aspect).min(brick.width * 0.56);
    draw_texture_ex(
        eyes,
        center - width * 0.5,
        brick.y + 3.,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            ..Default::default()
        },
    );

    let seed = brick.x * 0.37 + brick.y * 0.91;
    let age = (time * (0.55 + seed.sin() * 0.22) + seed).fract();
    let x = center + brick.width * 0.36 * seed.cos().signum();
    let y = brick.y + 4. + age * age * (brick.height - 8.);
    let r = (age * 5.).min(2.4);
    draw_rectangle(x - r, y - r, 2. * r, 2.5 * r, BLUE);
    draw_rectangle(x - r + 0.6, y - r, 1.55 * r, 2. * r, WATER);
}

pub fn drops(state: &Sauna, aspect: f32) {
    for p in &state.drops {
        let r = RADIUS;
        for (size, color) in [(r, BLUE), (r - 2., WATER)] {
            draw_triangle(
                *p + vec2(0., 2. - size * 1.95),
                *p + vec2(-size * 0.9 / aspect, 0.),
                *p + vec2(size * 0.9 / aspect, 0.),
                color,
            );
            draw_ellipse(p.x, p.y + 2., size / aspect, size, 0., color);
        }
        draw_rectangle(p.x - 4. / aspect, p.y - 1., 3. / aspect, 5., WHITE);
    }
}

pub fn bucket(state: &Sauna, x: f32, y: f32) {
    if !state.active() && state.drops.is_empty() && state.splash == 0. {
        return;
    }
    draw_rectangle_lines(x - 8., y - 13., 16., 11., 3., INK);
    draw_rectangle(x - 7., y - 12., 14., 1., LIGHTGRAY);
    draw_rectangle(x - 12., y - 9., 24., 13., INK);
    draw_rectangle(x - 10., y + 4., 20., 6., INK);
    draw_rectangle(x - 10., y - 7., 20., 13., BROWN);
    for i in 0..5 {
        draw_rectangle(
            x - 10. + 4. * i as f32,
            y - 7.,
            3.,
            13.,
            color_u8!(230, 148, 65, 255),
        );
    }
    for dy in [-5., 3.] {
        draw_rectangle(x - 11., y + dy, 22., 2., DARKGRAY);
    }
    let h = state.caught as f32 * 4.;
    draw_rectangle(x - 7., y + 4. - h, 14., h, WATER);
    if state.caught > 0 {
        draw_rectangle(x - 7., y + 4. - h, 14., 1., WHITE);
    }
    if state.splash > 0. {
        let t = 1. - 2. * state.splash;
        for i in -3..=3 {
            draw_rectangle(
                x + i as f32 * 6. * t,
                y - 7. - (1. - t) * ((i % 2) as f32 * 4. + 10.),
                3.,
                4.,
                WATER,
            );
        }
    }
}

pub fn announcement(state: &Sauna, lang: Language) {
    if !state.active() || state.remaining <= state.duration - 2.5 {
        return;
    }
    super::ui::set_ui_camera();
    // Anchor to the board, since portrait phones leave drag space below it.
    let (w, h) = miniquad::window::screen_size();
    let (_, bottom, _, height) = super::gameplay::game_viewport(w as i32, h as i32);
    let y = super::arcade::viewport().h * (0.5 - (bottom as f32 + 0.29 * height as f32) / h) - 27.;
    draw_rectangle(-116., y - 6., 232., 66., Color::new(0.06, 0.04, 0.12, 0.85));
    pixel_title("SCHWITZFÄSSLE!", y, 2.);
    label(
        lang.pick("Fang die Schweißtropfen!", "Catch the sweat drops!"),
        0.,
        y + 28.,
        17,
        WHITE,
    );
    label(
        lang.pick("3 Tropfen = 1 Extraball", "3 drops = 1 extra ball"),
        0.,
        y + 47.,
        16,
        WATER,
    );
    super::set_game_camera();
}
