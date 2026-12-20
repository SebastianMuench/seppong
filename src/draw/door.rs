use macroquad::prelude::*;

use super::arcade::{ARCADE_GOLD, CORAL, INK, PANEL, camera, label, viewport};
use crate::{
    entities::PowerUp,
    game::Game,
    minigames::door::{Challenge, Phase, ZONE},
};

pub fn input(press: Option<Vec2>) -> bool {
    press.is_some() || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter)
}

// Coordinates follow the 480 x 320 clubhouse artwork. Grow one branch per hit.
fn cracks(hits: u8) {
    let branches = [
        [(150, 214), (162, 216), (171, 230), (183, 234)],
        [(134, 231), (123, 236), (124, 249), (101, 265)],
        [(138, 206), (127, 198), (115, 200), (104, 178)],
        [(145, 236), (156, 251), (152, 267), (165, 283)],
    ];
    for branch in branches.iter().take(hits as usize) {
        let mut start = vec2(142., 222.);
        for &(x, y) in branch {
            let end = vec2(x as f32, y as f32);
            let steps = (end - start).abs().max_element() as i32;
            for i in 0..steps {
                let p = start.lerp(end, i as f32 / steps as f32).round();
                draw_rectangle(p.x, p.y + 2., 3., 3., ARCADE_GOLD);
                draw_rectangle(p.x, p.y, 3., 3., INK);
            }
            start = end;
        }
    }
}

fn scene(game: &Game, c: Challenge, view: Rect, scale: f32, center: f32) {
    let won = c.phase == Phase::Won;
    let swing = (c.punch / 0.25 * std::f32::consts::PI).sin();
    let sway = vec2((2.1 * c.elapsed).sin(), (3.3 * c.elapsed).cos());
    let mut cam = camera(view);
    cam.zoom *= scale;
    cam.target = vec2(240., 160. - center / scale) + sway * 2. + vec2(3., -2.) * swing;
    set_camera(&cam);
    draw_rectangle(-3., -3., 486., 326., PANEL);
    draw_texture(&game.textures.clubhouse[usize::from(won)], 0., 0., WHITE);
    if won {
        return;
    }
    cracks(c.hits);
    let hand = game.textures.power_up(PowerUp::Door);
    let pos = (vec2(315., 272.) + sway * 3.).lerp(vec2(158., 235.), swing);
    let size = hand.size() * (1.85 - 0.6 * swing);
    let corner = pos - size * 0.5;
    draw_texture_ex(
        hand,
        corner.x,
        corner.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            rotation: -0.22 * swing,
            ..Default::default()
        },
    );
}

fn meter(c: Challenge, width: f32, y: f32) {
    let x = width * (c.meter() - 0.5);
    draw_rectangle(-width / 2. - 3., y - 3., width + 6., 22., PANEL);
    draw_rectangle(-width / 2., y, width, 16., CORAL);
    draw_rectangle(-width * ZONE, y, width * ZONE * 2., 16., GREEN);
    draw_rectangle(-width / 2., y, width, 3., Color::new(1., 1., 1., 0.35));
    draw_rectangle(x - 5., y - 5., 10., 26., INK);
    draw_rectangle(x - 3., y - 3., 6., 22., WHITE);
}

pub fn draw(game: &Game, c: Challenge) {
    let v = viewport();
    let lang = game.settings.language;
    super::arcade::backdrop(c.phase == Phase::Won, c.elapsed + c.result_elapsed);
    let scale = ((v.h - 116.) / 320.).min(v.w / 414.);
    let gap = ((v.h - 320. * scale) / 2.).min(118.);
    let edge = 160. * scale;
    scene(game, c, v, scale, -10.);
    set_camera(&camera(v));
    let title = match c.phase {
        Phase::Ready => lang.pick("Mein Rucksack!", "My backpack!"),
        Phase::Play => lang.pick("Tür zu. Ich auch.", "Locked out. Loaded."),
        Phase::Won => lang.pick("Rucksack gerettet!", "Backpack rescued!"),
        Phase::Lost => lang.pick("Die Tür gewinnt!", "The door wins!"),
    };
    let y = -edge - gap * 0.52;
    label(title, 0., y, 25, ARCADE_GOLD);
    if c.phase == Phase::Play {
        let status = format!("{} / 5     {} s", c.hits, (20. - c.elapsed).ceil() as u8);
        draw_rectangle(-70., -edge - 7., 140., 25., INK);
        label(&status, 0., 5. - edge, 19, WHITE);
    }
    let caption = match c.phase {
        Phase::Ready => lang.pick("Tippen oder Leertaste", "Tap or press Space"),
        Phase::Play => lang.pick("Bei Grün zuschlagen!", "Punch on green!"),
        Phase::Won => lang.pick(
            "Steine weg! 15 s doppelte Kraft",
            "Smash! Double damage for 15 s",
        ),
        Phase::Lost => lang.pick("Dann eben morgen ...", "Maybe tomorrow ..."),
    };
    if matches!(c.phase, Phase::Ready | Phase::Play) {
        meter(c, (v.w - 50.).min(330.), edge + gap * 0.12);
    }
    label(caption, 0., edge + gap * 0.68, 18, WHITE);
}
