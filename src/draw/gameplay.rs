use macroquad::{
    camera::{Camera2D, set_camera},
    color::{Color, WHITE},
    math::{Rect as TextureRect, Vec2, vec2},
    miniquad::window::screen_size,
    shapes::draw_rectangle,
    texture::{DrawTextureParams, draw_texture_ex},
};

use crate::{
    BLOCKS_H, BLOCKS_W, WORLD_H, WORLD_W,
    entities::{BallEffect, CHARCOAL_BLOCK_FRAME_COUNT, CHARCOAL_BLOCK_FRAME_TIME, PowerUp},
    game::Game,
};

const FIRE_BALL_EFFECT_SCALE: f32 = 1.4;

pub fn draw_game(game: &Game) {
    let color = get_color(game);
    let sauna = &game.world.active.sauna;
    let aspect = board_aspect();
    super::sauna::announcement(sauna, game.settings.language);

    if let Some(pool) = &game.world.active.pool {
        super::pool::draw_pool(pool);
    }
    draw_player(game, color);
    super::lava_lamp::draw_blobs(&game.world.entities.lava_lamp);

    for (j, row) in game.world.entities.blocks.iter().enumerate().take(BLOCKS_H) {
        for (i, block) in row.iter().enumerate().take(BLOCKS_W) {
            if block.hits_left > 0 {
                let brick = block.rect(game.world.entities.grid, i, j);
                let crate::entities::BlockCoordinates {
                    x,
                    y,
                    width: block_width,
                    height: block_height,
                } = brick;
                let grill_active = game.world.active.grill_end_time > 0.0;
                let texture = if grill_active {
                    &game.textures.charcoal_block_sheet
                } else {
                    &game.textures.block
                };
                let source = if grill_active {
                    let frame_width = game.textures.charcoal_block_sheet.width()
                        / CHARCOAL_BLOCK_FRAME_COUNT as f32;
                    let frame_height = game.textures.charcoal_block_sheet.height();
                    let frame =
                        ((game.world.timers.now / CHARCOAL_BLOCK_FRAME_TIME) as usize + i + j)
                            % CHARCOAL_BLOCK_FRAME_COUNT;

                    Some(TextureRect::new(
                        frame as f32 * frame_width,
                        0.0,
                        frame_width,
                        frame_height,
                    ))
                } else {
                    None
                };

                let tint = match block.hits_left {
                    _ if grill_active || game.world.active.rainbow_mode_end_time > 0. => color,
                    2 => Color::from_rgba(80, 195, 255, 255),
                    3 => Color::from_rgba(255, 186, 60, 255),
                    _ => color,
                };
                draw_rectangle(
                    x + 1.,
                    y + 3.,
                    block_width - 2.,
                    block_height - 2.,
                    super::arcade::INK,
                );
                draw_texture_ex(
                    texture,
                    x + 1.,
                    y + 1.,
                    tint,
                    DrawTextureParams {
                        dest_size: Some(Vec2::new(block_width - 2., block_height - 3.)),
                        source,
                        ..Default::default()
                    },
                );

                draw_rectangle(
                    x + 4.,
                    y + 2.,
                    block_width - 8.,
                    1.5,
                    Color::new(1., 1., 1., 0.55),
                );
                draw_rectangle(
                    x + 3.,
                    y + block_height - 6.,
                    block_width - 6.,
                    3.,
                    Color::new(0.06, 0.04, 0.15, 0.38),
                );
                if sauna.active() {
                    super::sauna::face(
                        brick,
                        &game.textures.sauna_eyes,
                        game.world.timers.now as f32,
                        aspect,
                    );
                }
                // Keep durability readable during rainbow and charcoal effects.
                if block.hits_left > 1 {
                    let count = block.hits_left as f32;
                    let left = x + (block_width - count * 8.) / 2.;
                    let top = if sauna.active() {
                        y + block_height - 9.
                    } else {
                        y + block_height / 2. - 4.
                    };
                    draw_rectangle(
                        left - 1.,
                        top,
                        count * 8. + 2.,
                        8.,
                        Color::from_rgba(25, 30, 50, 255),
                    );
                    for mark in 0..block.hits_left {
                        draw_rectangle(left + mark as f32 * 8. + 2., top + 2., 4., 4., WHITE);
                    }
                }
            }
        }
    }

    for delivery in &game.world.active.forklifts {
        super::forklift::draw(game, delivery, aspect);
    }

    if let Some(effect) = &game.world.active.partybox {
        super::partybox::draw_partybox(game.textures.power_up(PowerUp::PartyBox), effect);
    }

    if let Some((time, caption)) = game
        .world
        .active
        .toast
        .as_ref()
        .and_then(|toast| toast.current_sweep())
    {
        super::toast::draw_toast(&game.textures.toast_sheet, time, caption);
    }

    if game.world.active.beamer_remaining > 0. {
        super::beamer::draw_beamer(game);
    }

    if let Some(pig) = &game.world.active.spider_pig {
        super::spider_pig::draw(game, pig, aspect);
    }
    game.effects.draw(false);
    // Keep the cap round even when the board is wider than it is tall.
    super::sauna::drops(sauna, aspect);
    if let Some(table) = &game.world.active.table {
        super::table::draw(table, &game.textures);
    }
    for ball in game.world.entities.balls.iter() {
        if game.world.timers.now < game.world.active.door_boost_end_time {
            macroquad::shapes::draw_circle_lines(
                ball.x,
                ball.y,
                ball.radius + 5.,
                3.,
                Color::from_rgba(255, 140, 50, 220),
            );
        }
        if ball.slow_remaining > 0. && !ball.is_held() {
            let alpha = (ball.slow_remaining * 6.).min(1.);
            macroquad::shapes::draw_circle_lines(
                ball.x,
                ball.y,
                ball.radius + 3.,
                1.8,
                Color::new(0.25, 0.95, 1., alpha),
            );
        }
        let radius = vec2(1. / aspect.min(1.), aspect.max(1.)) * ball.radius;
        match ball.ball_effect {
            BallEffect::Normal => {
                draw_texture_ex(
                    &game.textures.ball,
                    ball.x - radius.x,
                    ball.y - radius.y,
                    color,
                    DrawTextureParams {
                        dest_size: Some(radius * 2.),
                        ..Default::default()
                    },
                );
            }
            BallEffect::Fire { animation, .. } => {
                let fire_ball_effect_texture = &game.textures.fire_ball_effects[animation.frame];
                let effect_size = radius * 2.0 * FIRE_BALL_EFFECT_SCALE;
                let effect_offset = effect_size / 2.0;

                draw_texture_ex(
                    fire_ball_effect_texture,
                    ball.x - effect_offset.x,
                    ball.y - effect_offset.y,
                    color,
                    DrawTextureParams {
                        dest_size: Some(effect_size),
                        ..Default::default()
                    },
                );
            }
        }
    }

    super::light_switch::bulbs(game, aspect);
    for power_up in game.world.entities.falling_power_ups.iter() {
        game.effects.glow(power_up);
        let center = vec2(
            power_up.x + power_up.width / 2.,
            power_up.y + power_up.height / 2.,
        );
        if let Some(piece) = power_up.piece {
            crate::aldi_draw::piece(piece, center, power_up.height, aspect, true);
            continue;
        }
        super::pickups::draw(
            &game.textures,
            power_up.pickup.kind(),
            center,
            power_up.height,
            game.world.timers.now as f32,
            super::pickups::Display::Falling { tint: color },
        );
        if power_up.pickup.is_forged() {
            super::forge::embellish(center, vec2(power_up.width, power_up.height), power_up.age);
        }
    }
    if let Some(effect) = &game.world.active.kenner {
        super::kenner::draw_kenner(game, effect.elapsed * 6. / effect.duration());
    }
}

fn draw_player(game: &Game, color: Color) {
    if game.world.active.beer_fountain_end_time > 0.0 {
        super::fountain::draw_beer_fountain(game, color);
    } else {
        if let Some(outline) = &game.textures.paddle_outline {
            let paddle = &game.world.entities.player;
            let size = vec2(paddle.width, paddle.height);
            for (dx, dy) in [(-2., 0.), (2., 0.), (0., -2.), (0., 2.)] {
                draw_texture_ex(
                    outline,
                    paddle.x + dx,
                    paddle.y + dy,
                    Color::new(1., 0.88, 0.52, 0.9),
                    DrawTextureParams {
                        dest_size: Some(size),
                        ..Default::default()
                    },
                );
            }
        }
        draw_texture_ex(
            &game.textures.paddle,
            game.world.entities.player.x,
            game.world.entities.player.y,
            color,
            DrawTextureParams {
                dest_size: Some(Vec2::new(
                    game.world.entities.player.width,
                    game.world.entities.player.height,
                )),
                ..Default::default()
            },
        );
    }
}

pub fn board_aspect() -> f32 {
    let (width, height) = screen_size();
    let (_, _, w, h) = game_viewport(width as i32, height as i32);
    w.max(1) as f32 / h.max(1) as f32
}

pub(super) fn game_viewport(width: i32, height: i32) -> (i32, i32, i32, i32) {
    if crate::touch_layout() {
        return mobile_viewport(width, height);
    }
    desktop_viewport(width, height)
}

// Framebuffer coordinates start at the bottom left. Leave drag space below
// the bottle and keep the score and pause controls outside the bricks.
fn mobile_viewport(width: i32, height: i32) -> (i32, i32, i32, i32) {
    let short = width.min(height);
    if width * 2 >= height * 3 {
        let bottom = height / 12;
        let margin = (super::ui::HUD_WIDTH * height / WORLD_W as i32).max(86);
        let w = (width - 2 * margin).clamp(1, (height * 3 / 2).max(1));
        return ((width - w) / 2, bottom, w, height - bottom);
    }
    let top = (short / 5).max(72).min(height / 4);
    let h = (height - top - short / 7).min(width * 13 / 10).max(1);
    let w = width.min(h * 3 / 2);
    ((width - w) / 2, (height - h - top).max(0), w, h)
}

fn desktop_viewport(width: i32, height: i32) -> (i32, i32, i32, i32) {
    // Keep the full board when the HUD fits beside it. Otherwise leave a top margin.
    let side = width.min(height);
    let margin = if (width - side) / 2 >= super::ui::HUD_WIDTH * side / WORLD_W as i32 {
        0
    } else {
        super::ui::HUD_HEIGHT * side / WORLD_H as i32
    };
    let size = width.min(height - margin);
    // The viewport origin is at the bottom left.
    (
        (width - size) / 2,
        ((height - size) / 2).min(height - size - margin),
        size,
        size,
    )
}

pub fn paddle_target(screen_x: f32) -> f32 {
    let (width, height) = screen_size();
    let pixel_x = screen_x * macroquad::window::screen_dpi_scale();
    world_x(pixel_x, width as i32, height as i32)
}

fn world_x(pixel_x: f32, width: i32, height: i32) -> f32 {
    let (left, _, w, _) = game_viewport(width, height);
    (pixel_x - left as f32) * WORLD_W / w.max(1) as f32
}

pub fn aldi_tracker(a: crate::aldi::CussengAldi) {
    let (width, height) = screen_size();
    let (left, bottom, w, h) = game_viewport(width as i32, height as i32);
    let screen = vec2(width, height);
    let (center, step) = tracker_layout(screen, (left, bottom, w, h), crate::touch_layout());
    set_camera(&Camera2D {
        target: screen / 2.,
        zoom: vec2(2. / width, 2. / height),
        ..Default::default()
    });
    crate::aldi_draw::tracker(a, center, step);
}

fn tracker_layout(
    screen: macroquad::math::Vec2,
    (left, bottom, w, h): (i32, i32, i32, i32),
    mobile: bool,
) -> (macroquad::math::Vec2, macroquad::math::Vec2) {
    let right = screen.x - (left + w) as f32;
    let below = bottom as f32;
    let size = screen.min_element() * 0.085;
    if !mobile && right >= size * 0.55 {
        return (
            vec2(screen.x - right / 2., screen.y - below - h as f32 / 2.),
            vec2(0., size.min(right * 0.86)),
        );
    }
    if mobile || below >= size * 0.55 {
        let slot = size.min(below * 0.88);
        return (
            vec2(screen.x / 2., screen.y - below + slot * 0.58),
            vec2(slot, 0.),
        );
    }
    let top = screen.y - below - h as f32;
    (
        vec2(screen.x * 0.82, top / 2.),
        vec2(size.min(top * 0.86), 0.),
    )
}

#[test]
fn tracker_stays_outside_playfield() {
    for (w, h, mobile) in [
        (1440, 900, false),
        (900, 900, false),
        (600, 900, false),
        (390, 844, true),
        (844, 390, true),
    ] {
        let viewport = if mobile {
            mobile_viewport(w, h)
        } else {
            desktop_viewport(w, h)
        };
        let (p, step) = tracker_layout(vec2(w as f32, h as f32), viewport, mobile);
        let (x, y, width, height) = viewport;
        let radius = step.length() / 2.;
        assert!(radius > 0.);
        for center in [p - step, p, p + step] {
            assert!(
                center.x >= radius
                    && center.y >= radius
                    && center.x + radius <= w as f32
                    && center.y + radius <= h as f32
            );
            let below = center.y - radius >= (h - y) as f32;
            assert!(
                below
                    || center.x - radius >= (x + width) as f32
                    || center.y + radius <= (h - y - height) as f32
            );
            if mobile {
                assert!(below);
            } else if w > h {
                assert!(center.x - radius >= (x + width) as f32);
            }
        }
    }
}

pub fn set_game_camera() {
    camera_offset(macroquad::math::Vec2::ZERO);
}
pub fn camera_offset(offset: macroquad::math::Vec2) {
    // Camera viewports use framebuffer pixels, including on high-DPI displays.
    let (width, height) = screen_size();
    set_camera(&Camera2D {
        viewport: Some(game_viewport(width as i32, height as i32)),
        zoom: vec2(2.0 / WORLD_W, 2.0 / WORLD_H),
        target: vec2(WORLD_W / 2.0, WORLD_H / 2.0) + offset,
        ..Default::default()
    });
}

fn countdown_frame(remaining: f64) -> Option<(&'static str, f32)> {
    let beats = remaining * 3.;
    let digit = match beats.ceil() as u8 {
        3 => "3",
        2 => "2",
        1 => "1",
        _ => return None,
    };
    // Each digit pops in and settles during its third of the pause.
    let age = (beats.ceil() - beats) as f32;
    Some((digit, 1. + 0.25 * (1. - age).powi(4)))
}

pub fn draw_countdown(remaining: f64) {
    let Some((digit, scale)) = countdown_frame(remaining) else {
        return;
    };
    // Center on the playable area, excluding the drag space on phones.
    let (width, height) = screen_size();
    let viewport = game_viewport(width as i32, height as i32);
    let side = viewport.2.min(viewport.3) as f32;
    set_camera(&Camera2D {
        viewport: Some(viewport),
        zoom: vec2(2. / viewport.2 as f32, 2. / viewport.3 as f32),
        ..Default::default()
    });
    let unit = (side / 54. * scale).round().max(1.);
    super::arcade::pixel_title(digit, -3.875 * unit, unit);
}

fn get_color(game: &Game) -> Color {
    if game.world.active.rainbow_mode_end_time > 0.0 {
        let t = game.world.timers.now as f32;
        Color::new(
            (t * 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 2.0).sin() * 0.5 + 0.5,
            (t * 2.0 + 4.0).sin() * 0.5 + 0.5,
            1.0,
        )
    } else {
        WHITE
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn countdown_shows_three_equal_beats_then_disappears() {
        for (frame, digit) in ["3", "2", "1"].iter().enumerate() {
            for i in 0..20 {
                let left = (60 - frame * 20 - i) as f64 / 60.;
                assert_eq!(super::countdown_frame(left).unwrap().0, *digit);
            }
        }
        assert!(super::countdown_frame(0.).is_none());
    }

    use super::*;

    #[test]
    fn phone_board_leaves_room_for_touches_and_controls() {
        for (width, height) in [(402, 670), (320, 480), (750, 318), (568, 280)] {
            let (left, bottom, w, h) = mobile_viewport(width, height);
            assert!(bottom >= 20 && left >= 0 && left + w <= width && bottom + h <= height);
            if height > width {
                assert!(height - bottom - h >= width * 6 / 100 + 50);
                assert_eq!(w, width);
                assert!(h > w);
            } else {
                assert!(left >= height * super::super::ui::HUD_WIDTH / 500);
                assert!(w > h);
            }
        }
    }

    #[test]
    fn touch_positions_follow_the_visible_playfield() {
        assert_eq!(world_x(227., 844, 390), 0.);
        assert_eq!(world_x(422., 844, 390), WORLD_W / 2.);
        assert_eq!(world_x(617., 844, 390), WORLD_W);
        assert_eq!(world_x(195., 390, 844), WORLD_W / 2.);
        assert_eq!(world_x(390., 780, 1688), WORLD_W / 2.);
    }

    #[test]
    fn playfield_stays_centered_when_margins_fit_the_hud() {
        assert_eq!(game_viewport(3840, 2160), (840, 0, 2160, 2160));
        assert_eq!(game_viewport(3440, 1440), (1000, 0, 1440, 1440));
        assert_eq!(game_viewport(900, 1601), (0, 350, 900, 900));
    }

    #[test]
    fn square_windows_leave_space_above_the_bricks() {
        assert_eq!(game_viewport(800, 800), (24, 0, 752, 752));
        assert_eq!(world_x(24., 800, 800), 0.);
        assert_eq!(world_x(776., 800, 800), WORLD_W);
    }
}
