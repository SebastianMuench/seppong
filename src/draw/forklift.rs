use crate::{
    BLOCKS_W, WORLD_W,
    game::Game,
    power_ups::{PowerUp, forklift::Delivery},
};
use macroquad::prelude::*;

pub fn draw(game: &Game, delivery: &Delivery, aspect: f32) {
    let entities = &game.world.entities;
    let block = entities.blocks.as_flattened()[delivery.from];
    let Some(brick) = block.carried else { return };
    if block.hits_left == 0 {
        return;
    }
    let target = entities
        .grid
        .block_rect(delivery.to % BLOCKS_W, delivery.to / BLOCKS_W);
    draw_rectangle_lines(
        target.x + 1.,
        target.y + 1.,
        target.width - 2.,
        target.height - 2.,
        2.,
        Color::new(1., 0.8, 0.12, 0.7),
    );

    // Keep facing the same way for the entire trip. Back up if the cab
    // would otherwise start or finish outside the playfield.
    let scale = aspect.sqrt();
    let size = vec2(99. / scale, 66. * scale);
    let cab = size.x * 0.8;
    let start = (delivery.from % BLOCKS_W) as f32 * brick.width;
    let flip = target.x < cab
        || (start.max(target.x) + brick.width + cab <= WORLD_W
            && (start < cab || target.x < start));
    let desired_x = if flip {
        brick.x + brick.width + cab - size.x
    } else {
        brick.x - cab
    };
    let x = desired_x.clamp(0., WORLD_W - size.x);
    let forks = brick.y + brick.height;
    let lift = ((desired_x - x).abs() / (0.25 * size.x)).min(1.);
    let y = (forks - size.y * 0.9 * (1. - lift)).max(0.);
    draw_texture_ex(
        game.textures.power_up(PowerUp::Forklift),
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            flip_x: flip,
            ..Default::default()
        },
    );
    draw_rectangle(brick.x, forks, brick.width, 3., super::arcade::INK);
    draw_rectangle(brick.x, forks, brick.width, 1.5, LIGHTGRAY);
}
