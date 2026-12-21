use crate::{
    WORLD_H, WORLD_W,
    game::Game,
    power_ups::spider_pig::{FALL, SpiderPig, Web},
};
use macroquad::prelude::*;

pub fn draw(game: &Game, pig: &SpiderPig, aspect: f32) {
    let sprite = &game.textures.spider_pig;
    let width = 64. / aspect.sqrt();
    let height = width * aspect * sprite.height() / sprite.width();
    let entry = (pig.age / 0.65).min(1.);
    let fall = (pig.age - pig.duration()).max(0.) / FALL;
    let travel = 0.5 + (pig.age.min(pig.duration()) - 0.65).max(0.) / 3.;
    let right = travel % 2. < 1.;
    let x = width / 2. + (WORLD_W - width) * (1. - (travel % 2. - 1.).abs());
    let y = height * (entry - 1.)
        + height * (entry * std::f32::consts::PI).sin()
        + (WORLD_H + height) * fall * fall;
    let center = vec2(x, y + height / 2.);
    if let Some((row, col, web)) = pig.web() {
        let entities = &game.world.entities;
        let brick = entities.blocks[row][col].rect(entities.grid, col, row);
        let target = vec2(brick.x + brick.width / 2., brick.y + brick.height / 2.);
        let start = center + vec2(width * if right { 0.39 } else { -0.39 }, -height * 0.14);
        let end = match web {
            Web::Shooting(t) => start.lerp(target, t),
            Web::Pulling(t) => {
                let p = target.lerp(start, t * t);
                let size = vec2(brick.width, brick.height) * (1. - t * t);
                draw_texture_ex(
                    &game.textures.block,
                    p.x - size.x / 2.,
                    p.y - size.y / 2.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(size),
                        rotation: t * 1.8,
                        ..Default::default()
                    },
                );
                p
            }
        };
        draw_line(start.x, start.y, end.x, end.y, 3., super::arcade::INK);
        draw_line(start.x, start.y, end.x, end.y, 1.5, WHITE);
        for i in 0..3 {
            let ray = Vec2::from_angle(i as f32 * std::f32::consts::PI / 3.) * 6.;
            draw_line(
                end.x - ray.x,
                end.y - ray.y,
                end.x + ray.x,
                end.y + ray.y,
                1.5,
                WHITE,
            );
        }
    }

    let rotation = std::f32::consts::PI * (1. - entry) + 0.4 * fall;
    let stride = (pig.age * 18. + fall * 24.).sin();
    // The bottom 14% of the sprite contains only the two pairs of hooves.
    let feet = 0.14;
    let step = stride * height * (0.045 + fall * 0.06);
    let belly = step.abs() * 0.45;
    for (left, top, w, h, offset, lift) in [
        (0., 0., 1., 1. - feet, 0., 0.),
        (0., 1. - feet, 0.5, feet, step, step.max(0.)),
        (0.5, 1. - feet, 0.5, feet, -step, (-step).max(0.)),
    ] {
        let source = Rect::new(
            left * sprite.width(),
            top * sprite.height(),
            w * sprite.width(),
            h * sprite.height(),
        );
        let dx = if right { left } else { 1. - left - w };
        let dy = if top == 0. { height * feet } else { lift };
        let size = vec2(
            width * w,
            height * h + if top == 0. { belly } else { -lift },
        );
        draw_texture_ex(
            sprite,
            x + (dx - 0.5) * width + offset,
            y + dy,
            WHITE,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(size),
                rotation,
                pivot: Some(center),
                flip_x: !right,
                flip_y: true,
            },
        );
    }
}
