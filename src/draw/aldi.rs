use crate::{WORLD_H, WORLD_W, aldi::CussengAldi};
use macroquad::prelude::*;

thread_local! {
    static ATLAS: Texture2D = {
        let texture=Texture2D::from_file_with_format(include_bytes!("../../assets/aldi-poses.png"),None);
        texture.set_filter(FilterMode::Nearest);
        texture
    };
}
fn sprite(index: usize, pos: Vec2, size: Vec2, tint: Color, angle: f32) {
    ATLAS.with(|tex| {
        draw_texture_ex(
            tex,
            pos.x - size.x / 2.,
            pos.y - size.y / 2.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(index as f32 * 40., 0., 40., 40.)),
                dest_size: Some(size),
                rotation: angle,
                ..Default::default()
            },
        )
    });
}
pub fn piece(index: usize, pos: Vec2, h: f32, aspect: f32, lit: bool) {
    sprite(
        index,
        pos,
        vec2(h / aspect.min(1.), h * aspect.max(1.)),
        if lit {
            WHITE
        } else {
            Color::new(0.19, 0.22, 0.35, 0.85)
        },
        0.,
    );
}
pub fn shake(a: CussengAldi) -> Vec2 {
    let t = a.summon_time().unwrap_or(0.);
    let strength = if (2.0..2.45).contains(&t) {
        6.
    } else if (0.50..0.61).contains(&a.cooldown) {
        4.
    } else {
        return Vec2::ZERO;
    };
    Vec2::from_angle((t + a.cooldown) * 167.) * strength
}
pub fn draw(a: CussengAldi, aspect: f32) {
    let scale = vec2(1. / aspect, 1.);
    let span = WORLD_H.min(WORLD_W * aspect);
    let center = vec2(WORLD_W, WORLD_H) * 0.5;
    if let Some(t) = a.summon_time() {
        summon(t, center, scale, span);
        return;
    }
    if a.complete() {
        attack(a, span, scale);
    }
}

pub fn tracker(a: CussengAldi, hud: Vec2, step: Vec2) {
    let h = step.length() * 0.88;
    let size = Vec2::splat(h);
    if !a.complete() {
        for (i, &owned) in a.owned.iter().enumerate() {
            let p = hud + step * (i as f32 - 1.);
            draw_rectangle(
                p.x - h * 0.5,
                p.y - h * 0.5,
                h,
                h,
                Color::new(0.65, 0.73, 0.85, 0.6),
            );
            sprite(i, p, size, if owned { WHITE } else { BLACK }, 0.);
        }
        return;
    }
    for i in 0..4 {
        let r = h * (0.42 + i as f32 * 0.045);
        draw_circle(hud.x, hud.y, r, GOLD.with_alpha(0.32));
    }
    ATLAS.with(|tex| {
        draw_texture_ex(
            tex,
            hud.x - h / 2.,
            hud.y - h / 2.,
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new(131., 0., 18., 18.)),
                dest_size: Some(size),
                ..Default::default()
            },
        )
    });
}

fn attack(a: CussengAldi, span: f32, scale: Vec2) {
    let t = 0.8 - a.cooldown;
    if t >= 0.5 {
        return;
    }
    let dir = [Vec2::X, vec2(0.8, 0.6), vec2(-0.5, 0.86), Vec2::Y][a.pose - 1];
    let p = a.target
        + dir
            * WORLD_W
            * 2.
            * if t < 0.18 {
                -((0.18 - t) / 0.18).powi(2)
            } else {
                ((t - 0.18) / 0.32).powi(2)
            };
    for i in -3i32..=3 {
        let q = p + dir.perp() * i as f32 * 7.;
        let end = q - dir * (100. - i.abs() as f32 * 12.);
        draw_line(q.x, q.y, end.x, end.y, 3., GOLD);
    }

    if t >= 0.18 {
        let u = (t - 0.18) / 0.32;
        for i in 0..24 {
            let v = Vec2::from_angle(i as f32 * 2.4) * span * 0.19 * scale;
            let q = a.target + v * u;
            let e = q + v * 0.4 * (1. - u);
            draw_line(q.x, q.y, e.x, e.y, 5. * (1. - u), GOLD);
            draw_rectangle(e.x, e.y + 45. * u * u, 6., 6., ORANGE);
        }
    }
    if a.pose > 0 {
        sprite(
            3 + a.pose,
            p,
            scale * span * 0.19,
            WHITE,
            [0.25, 0.35, -0.75, 0.][a.pose - 1],
        );
    }
}
fn summon(t: f32, c: Vec2, scale: Vec2, span: f32) {
    let fade = ((3.8 - t) * 5.).clamp(0., 1.);
    draw_rectangle(
        -12.,
        -12.,
        WORLD_W + 24.,
        WORLD_H + 24.,
        Color::new(0.02, 0.02, 0.11, 0.9 * fade * (t * 3.).min(1.)),
    );
    if t < 0.4 {
        return;
    }
    let angle = (t - 0.9).max(0.) * 2. + (t - 2.).max(0.).powi(2) * 24.;
    if t >= 1.4 {
        for (i, color) in [RED, ORANGE, GOLD, SKYBLUE].into_iter().enumerate() {
            let radius = span * (0.39 + i as f32 * 0.012);
            for k in 0..72 {
                let point = |j: f32| {
                    c + Vec2::from_angle(j * std::f32::consts::TAU / 72. + angle) * scale * radius
                };
                let p = point(k as f32);
                let q = point(k as f32 + 1.);
                draw_line(p.x, p.y, q.x, q.y, span * 0.009, color.with_alpha(fade));
            }
        }
    }
    if t < 2.5 {
        let radius =
            span * (0.27 + ((0.9 - t) * 2.).max(0.).powi(2) * 1.5) * ((2.5 - t) * 10.).min(1.);
        let points =
            [0., 1., 2.].map(|i| c + Vec2::from_angle(angle + i * 2.0944 - 1.57) * radius * scale);
        for (i, p) in points.into_iter().enumerate() {
            if t >= 1.4 {
                let mut start = p;
                for j in 1..=12 {
                    let q = p.lerp(points[(i + 1) % 3], j as f32 / 12.)
                        + vec2(0., (j as f32 * 33. + t * 70.).sin() * 9.);
                    draw_line(start.x, start.y, q.x, q.y, 8., ORANGE);
                    draw_line(start.x, start.y, q.x, q.y, 3., YELLOW);
                    start = q;
                }
            }
            sprite(i, p, scale * span * 0.2, WHITE, 0.);
        }
    }
    if (2.4..2.8).contains(&t) {
        draw_rectangle(
            -10.,
            -10.,
            WORLD_W + 20.,
            WORLD_H + 20.,
            WHITE.with_alpha((2.8 - t) * 2.5),
        );
    }
    if t >= 2.7 {
        let p = c + vec2(WORLD_W * ((t - 3.57).max(0.) / 0.23).powi(2), -span * 0.07);
        sprite(
            3,
            p,
            scale * span * 0.64 * ((t - 2.7) * 5.).min(1.),
            WHITE,
            0.,
        );
    }
    if t >= 3.1 {
        draw_rectangle(
            c.x - span * scale.x * 0.49,
            c.y + span * 0.25,
            span * scale.x * 0.98,
            span * 0.115,
            BLACK.with_alpha(0.94 * fade),
        );
        title(c + vec2(0., span * 0.27), scale * span / 78., fade);
    }
}
fn title(center: Vec2, pixel: Vec2, fade: f32) {
    // Five-bit rows for CUSSENG ALDI.
    let glyphs = [
        [15, 16, 16, 16, 15],
        [17, 17, 17, 17, 14],
        [15, 16, 14, 1, 30],
        [31, 16, 30, 16, 31],
        [17, 25, 21, 19, 17],
        [15, 16, 23, 17, 15],
        [14, 17, 31, 17, 17],
        [16, 16, 16, 16, 31],
        [30, 17, 17, 17, 30],
        [31, 4, 4, 4, 31],
    ];
    for (i, g) in [0, 1, 2, 2, 3, 4, 5, 10, 6, 7, 8, 9]
        .into_iter()
        .enumerate()
    {
        if g == 10 {
            continue;
        }
        for (row, bits) in glyphs[g].iter().enumerate() {
            for x in 0..5 {
                if bits & (16 >> x) != 0 {
                    let p = center + pixel * vec2((6 * i + x) as f32 - 35.5, row as f32);
                    draw_rectangle(
                        p.x,
                        p.y,
                        pixel.x + 0.2,
                        pixel.y * 1.6,
                        BROWN.with_alpha(fade),
                    );
                    draw_rectangle(
                        p.x,
                        p.y,
                        pixel.x + 0.2,
                        pixel.y + 0.2,
                        GOLD.with_alpha(fade),
                    );
                }
            }
        }
    }
}
