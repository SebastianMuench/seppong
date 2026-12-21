use macroquad::prelude::*;

const INK: Color = color_u8!(29, 19, 39, 255);
const STEEL: Color = color_u8!(146, 182, 207, 255);

// One pixel per cell, shared by the gallery and the falling pickup.
pub fn icon() -> Image {
    let rows = [
        "......#####.....####",
        "....##rrrrr#...#wwws#",
        "...#rhhhhhrr#.#wsssds#",
        "..#rhhrrrrrb#..#sddds#",
        "..#hrbb#####r#..#dss#",
        ".#rrb##.....##..#g##",
        ".#rb##ooooooo#.#g#",
        ".#rb#ooyyooyy##g#",
        ".#bb#oogg o gg#g#",
        "..#br#oooooo#gg#...y",
        ".#rrrb######rg#..g.y",
        "#rhhrrbbrrb#bb#...g.g",
        "#rrrb#gggg#ggg#..yyy",
        "#bb#ggbbbg###########",
        "#bb#ggg##wwwwwwwwwwww#",
        ".#br###b#sssssssssss#",
        ".#bbbrrb##ddddddss##",
        ".#bbbbbb###dssdd##",
        "..#ooo##..#dssd#",
        ".#oooo#..#dssssd#",
        ".######.##########",
    ];
    let mut image = Image::gen_image_color(22, 21, BLANK);
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            let color = match cell {
                b'#' | b'o' | b' ' => INK,
                b'h' => color_u8!(255, 104, 60, 255),
                b'r' => color_u8!(221, 36, 48, 255),
                b'b' => color_u8!(126, 20, 52, 255),
                b'g' => ORANGE,
                b'y' => YELLOW,
                b'w' => WHITE,
                b's' => STEEL,
                b'd' => color_u8!(66, 75, 110, 255),
                _ => continue,
            };
            image.set_pixel(x as u32, y as u32, color);
        }
    }
    image
}

fn hammer(grip: Vec2, angle: f32, scale: f32) {
    // Local pixel coordinates keep the bevels and handle aligned through the swing.
    let axis = Vec2::from_angle(angle) * scale;
    let bar = |x: f32, y: f32, w: f32, h: f32, color| {
        let a = grip + axis * x + axis.perp() * y;
        let b = a + axis * w;
        draw_line(a.x, a.y, b.x, b.y, h * scale, color);
    };
    bar(-2., 0., 15., 5., INK);
    bar(-1., 0., 12., 3., CRIMSON);
    bar(0., -1., 10., 1., ORANGE);
    for x in [-1., 3., 7.] {
        bar(x, 0., 1.5, 3., GOLD);
    }
    bar(8., 0., 10., 16., INK);
    bar(9., 0., 8., 14., SHADOW);
    bar(11., 0., 6., 14., STEEL);
    bar(15., 0., 2., 14., WHITE);
    for y in [-7., 7.] {
        bar(7., y, 12., 4., INK);
        bar(8., y, 10., 2., ORANGE);
        bar(11., y, 7., 2., GOLD);
        bar(16., y, 2., 2., WHITE);
    }
    bar(9., 0., 8., 6., INK);
    bar(10., 0., 6., 4., ORANGE);
    bar(12., 0., 3., 4., YELLOW);
    bar(13., 0., 1., 2., WHITE);
}

const CRIMSON: Color = color_u8!(172, 37, 45, 255);
const SHADOW: Color = color_u8!(67, 69, 103, 255);

pub fn counter(charges: u32, x: f32, y: f32) {
    if charges == 0 {
        return;
    }
    // Stepped brass rim and a red enamel inset behind the hammer.
    let panel = |inset: f32, color| {
        let w = 62. - 2. * inset;
        let h = 24. - 2. * inset;
        draw_rectangle(x + inset + 3., y - h / 2., w - 6., h, color);
        draw_rectangle(x + inset, y - h / 2. + 3., w, h - 6., color);
    };
    panel(0., INK);
    panel(1., ORANGE);
    panel(2., INK);
    draw_rectangle(x + 5., y - 11., 52., 1., GOLD);
    draw_rectangle(x + 3., y - 7., 21., 14., CRIMSON);
    draw_rectangle(x + 5., y - 10., 17., 20., CRIMSON);
    draw_rectangle(x + 6., y - 10., 15., 2., RED);
    hammer(vec2(x + 8., y + 7.), -0.89, 0.86);
    super::arcade::label(&charges.to_string(), x + 42., y - 2., 17, WHITE);
    // Each pickup adds a bank of five. The number includes all banks.
    let lit = (charges - 1) % 5 + 1;
    for i in 0..5 {
        let left = x + 27. + i as f32 * 6.;
        draw_rectangle(left, y + 5., 5., 4., if i < lit { ORANGE } else { SHADOW });
        if i < lit {
            draw_rectangle(left, y + 5., 5., 2., GOLD);
        }
    }
}

pub fn embellish(center: Vec2, size: Vec2, age: f32) {
    let side = if center.x > crate::WORLD_W / 2. {
        -1.
    } else {
        1.
    };
    let badge = center + vec2(side * size.x * 0.4, -size.y * 0.35);
    draw_rectangle(badge.x - 8., badge.y - 8., 16., 16., INK);
    draw_rectangle(badge.x - 6., badge.y - 2., 12., 4., GOLD);
    draw_rectangle(badge.x - 2., badge.y - 6., 4., 12., GOLD);
    for i in 0..6 {
        let phase = i as f32 * 1.047 + age * 2.;
        let p = center + Vec2::from_angle(phase) * (size * 0.5 + Vec2::splat(3.));
        let r = 2.5 + (phase * 5. + age).sin() * 1.5;
        draw_rectangle(p.x - r, p.y - 1., r * 2., 2., GOLD);
        draw_rectangle(p.x - 1., p.y - r, 2., r * 2., YELLOW);
    }
    if age < 0.6 {
        strike(badge, side, age);
    }
}

fn strike(badge: Vec2, side: f32, age: f32) {
    const IMPACT: f32 = 0.14;
    let t = age - IMPACT;
    let grip = badge + vec2(side * 26., -18.);
    let direction = |lift: f32| {
        if side < 0. {
            -lift
        } else {
            lift - std::f32::consts::PI
        }
    };
    if t < 0.32 {
        // Accelerate into the badge, hold for a beat, then bounce away.
        let lift = if t < 0. {
            1.65 * (1. - (age / IMPACT).powi(3))
        } else {
            let bounce = ((t - 0.035) / 0.23).clamp(0., 1.);
            1.15 * (1. - (1. - bounce).powi(3))
        };
        if t < 0.06 {
            let length = (1.65 - lift) * (1. - t.max(0.) / 0.06);
            for i in 0..12 {
                let a = lift + length * i as f32 / 12.;
                let b = a + length / 12.;
                for (radius, width, color) in
                    [(27., 12., color_u8!(255, 96, 12, 125)), (33., 3., GOLD)]
                {
                    let p = grip + Vec2::from_angle(direction(a)) * radius;
                    let q = grip + Vec2::from_angle(direction(b)) * radius;
                    if length > 0.01 {
                        draw_line(p.x, p.y, q.x, q.y, width * (1. - i as f32 / 13.), color);
                    }
                }
            }
        }
        let scale = 2. * ((0.32 - t) / 0.15).min(1.);
        hammer(grip, direction(lift), scale);
    }
    if t < 0. {
        return;
    }
    // Hot core, then short streaks that cool and fall under gravity.
    if t < 0.13 {
        let flash = 1. - t / 0.13;
        for i in 0..8 {
            let ray = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
            let tip = badge + ray * flash * if i % 2 == 0 { 31. } else { 19. };
            draw_triangle(badge + ray.perp() * 6., badge - ray.perp() * 6., tip, GOLD);
        }
        draw_poly(badge.x, badge.y, 8, 14. * flash, 0., WHITE);
    }
    for i in 0..13 {
        let speed = 75. + (i * 37 % 88) as f32;
        let velocity = Vec2::from_angle(i as f32 * 2.4) * speed - vec2(0., 52.);
        let life = 0.25 + (i % 4) as f32 * 0.065;
        if t >= life {
            continue;
        }
        let p = badge + velocity * t + vec2(0., 270. * t * t);
        let heat = 1. - t / life;
        let tail = p - (velocity + vec2(0., 540. * t)) * (0.075 * heat);
        draw_line(tail.x, tail.y, p.x, p.y, 3. * heat, ORANGE);
        draw_rectangle(
            p.x - 1.,
            p.y - 1.,
            3.,
            3.,
            if heat > 0.55 { WHITE } else { GOLD },
        );
    }
}
