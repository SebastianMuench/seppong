use crate::game::Game;
use macroquad::prelude::*;

pub fn draw_beer_fountain(game: &Game, tint: Color) {
    let jet = game.world.entities.player.beer_fountain_rect();
    let bottle = game.world.entities.player.upright_beer_bottle_rect();
    let remaining = game.world.active.beer_fountain_end_time - game.world.timers.now;
    let t = (game.world.active.beer_fountain_duration - remaining).max(0.) as f32;
    let x = jet.x + jet.width / 2.;
    // Crop the cap at the neck of each sprite, keeping the base in place.
    let texture = &game.textures.upright_beer_bottle;
    let (bottle, cap) = super::bottle::upright(
        texture,
        Rect::new(bottle.x, bottle.y, bottle.width, bottle.height),
    );
    let rim = bottle.y + bottle.h * cap / texture.height();
    let base = rim + 1.;
    let shade = |r, g, b| {
        Color::new(
            tint.r * r as f32 / 255.,
            tint.g * g as f32 / 255.,
            tint.b * b as f32 / 255.,
            tint.a,
        )
    };
    let edge = shade(106, 49, 13);
    let amber = shade(210, 98, 9);
    let gold = shade(255, 171, 13);
    let light = shade(255, 218, 69);
    let cream = shade(255, 230, 169);
    let foam = shade(255, 252, 227);

    // Keep the mouth pinned while pressure waves travel up the stream.
    let rise = 1. - (1. - t / 0.18).max(0.).powi(3);
    let height = (base - jet.y - 15. + 3. * (t * 9.).sin()) * rise;
    let center = |h: f32| x + h / jet.height * 3. * (h * 0.07 - t * 10.).sin();
    for row in 0..(height / 2.).ceil() as i32 {
        let h = row as f32 * 2.;
        let y = base - h - 2.;
        let wave = (h * 0.15 - t * 19.).sin();
        let radius = (5. + (h / 36.).min(1.) * (8. + wave) + h / jet.height * 3.).round();
        let left = center(h) - radius;
        let width = radius * 2.;
        draw_rectangle(left, y, width, 2., edge);
        draw_rectangle(left + 1., y, width - 2., 2., amber);
        draw_rectangle(left + 2., y, width - 5., 2., gold);
        draw_rectangle(left + 3., y, 2. + wave, 2., light);
    }

    // Stagger the bubbles so they emerge from the neck in a continuous flow.
    for i in 0..19 {
        let seed = i as f32;
        let h = (t * (128. + (i % 3) as f32 * 23.) + seed * jet.height / 19.) % jet.height;
        if h < height {
            let bx = center(h) + (h / 40.).min(1.) * 8. * (seed * 7. + t * 3.).sin();
            let size = 1. + (i % 3) as f32;
            draw_rectangle(
                bx - size / 2.,
                base - h - size * 1.6,
                size,
                size * 1.6,
                if i % 3 == 0 { foam } else { light },
            );
        }
    }

    let top = base - height;
    for i in 0..12 {
        let seed = i as f32;
        let age = (t * 1.6 + seed * 0.37).fract();
        let side = if i % 2 == 0 { -1. } else { 1. };
        let dx = side * (11. + age * (18. + seed));
        let dy = age * (96. * age - 54. - seed * 2.);
        let size = (1. - age) * 3.5 * rise;
        draw_circle(
            center(height) + dx * rise,
            top + dy * rise,
            size,
            if i % 3 == 0 { gold } else { foam },
        );
    }

    // Overlap the foam lobes before shading to give the head a single outline.
    let head = [
        (-14., 5., 8.),
        (14., 4., 9.),
        (-7., -3., 10.),
        (6., -4., 9.),
        (1., 6., 10.),
    ];
    for (border, offset, color) in [(1.5, 0., edge), (0., 0., cream), (-1.5, -2., foam)] {
        for (dx, dy, r) in head {
            let bob = (t * 10. + dx).sin() * 2.;
            draw_circle(
                center(height) + dx * rise,
                top + (dy + offset + bob) * rise,
                (r + border) * rise,
                color,
            );
        }
    }

    draw_texture_ex(
        texture,
        bottle.x,
        rim,
        tint,
        DrawTextureParams {
            source: Some(Rect::new(0., cap, texture.width(), texture.height() - cap)),
            dest_size: Some(vec2(bottle.w, bottle.y + bottle.h - rim)),
            ..Default::default()
        },
    );

    // Draw the front lip over the jet so it appears to come from inside the neck.
    draw_rectangle(x - 6., rim - 1., 12., 3., edge);
    draw_rectangle(x - 5., rim, 10., 1., amber);
    for (dx, radius) in [(-4., 2.4), (-1., 1.7), (4., 2.)] {
        let r = radius + 0.4 * (t * 13. + dx).sin();
        draw_circle(x + dx, rim - 1., r, cream);
        draw_circle(x + dx, rim - 1.6, r * 0.7, foam);
    }
}
