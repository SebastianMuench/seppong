use super::arcade::{self, ARCADE_GOLD, CORAL, INK, MUTED, PANEL, label, viewport};
use crate::{
    entities::PowerUp,
    game::Game,
    minigames::{
        ChallengeOutcome,
        light_switch::{
            Answer::{self, *},
            Challenge, LIMIT, insult,
        },
    },
};
use macroquad::prelude::*;

struct Panel {
    plate: Rect,
    skip: Rect,
}

impl Panel {
    fn new(v: Rect) -> Self {
        let size = (v.h - 154.).min(v.w - 50.).min(240.);
        Self {
            plate: Rect::new(-size / 2., -size / 2. - 6., size, size),
            skip: Rect::new(-84., size / 2. + 7., 168., 40.),
        }
    }

    fn rocker(&self, side: Answer) -> Rect {
        let unit = self.plate.w / 48.;
        let x = if side == Left { -16. } else { 1. };
        Rect::new(x * unit, self.plate.y + 8. * unit, 15. * unit, 30. * unit)
    }

    fn at(&self, p: Vec2) -> Option<Answer> {
        if self.skip.contains(p) {
            return Some(Skip);
        }
        [Left, Right]
            .into_iter()
            .find(|&side| self.rocker(side).contains(p))
    }
}

pub fn input(c: &mut Challenge, press: Option<Vec2>) -> Option<Answer> {
    if let Some(press) = press {
        let view = viewport();
        if let Some(answer) = Panel::new(view).at(arcade::camera(view).screen_to_world(press)) {
            return Some(answer);
        }
    }
    let choice = if is_key_pressed(KeyCode::Left) {
        Some(Left)
    } else if is_key_pressed(KeyCode::Right) {
        Some(Right)
    } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Down) {
        Some(Skip)
    } else {
        None
    };
    c.keyboard_answer(
        choice,
        is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter),
    )
}

// Split long clubhouse remarks close to their midpoint on narrow screens.
fn caption(line: &str, y: f32, width: f32, color: Color) {
    let fits = |s: &str, size| {
        let (font, aspect) = arcade::typography(size);
        measure_text(s, None, font, 1.).width * aspect <= width
    };
    let (a, b) = if fits(line, 26) {
        (line, "")
    } else {
        line.match_indices(' ')
            .min_by_key(|(i, _)| (i * 2).abs_diff(line.len()))
            .map(|(i, _)| (&line[..i], &line[i + 1..]))
            .unwrap_or((line, ""))
    };
    let size = (12..=26)
        .rev()
        .find(|&s| fits(a, s) && fits(b, s))
        .unwrap_or(12);
    let offset = if b.is_empty() { 0. } else { size as f32 * 0.55 };
    // Keep the text legible over the bricks at both ends of a fade.
    let draw_line = |text: &str, y: f32| {
        for (dx, dy) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            label(text, dx, y + dy, size, BLACK);
        }
        label(text, 0., y, size, color);
    };
    draw_line(a, y - offset);
    if !b.is_empty() {
        draw_line(b, y + offset);
    }
}

pub fn draw(game: &Game, c: Challenge) {
    let view = viewport();
    let panel = Panel::new(view);
    let r = panel.plate;
    let lang = game.settings.language;
    let won = c.result == Some(ChallengeOutcome::Won);
    arcade::backdrop(won, c.elapsed);
    let highlighted = c
        .selected
        .or_else(|| panel.at(arcade::camera(view).screen_to_world(mouse_position().into())));
    let (title, color) = match c.result {
        Some(ChallengeOutcome::Lost) => (insult(c.insult, lang), CORAL),
        Some(ChallengeOutcome::Won) => (
            lang.pick("Geistesblitz! +3 Glühbirnen", "Bright idea! +3 bulbs"),
            ARCADE_GOLD,
        ),
        _ => (c.question(lang), WHITE),
    };
    caption(title, r.y - 39., view.w - 28., color);
    let width = (view.w - 48.).min(340.);
    draw_rectangle(-width / 2., r.y - 11., width, 5., PANEL);
    if c.result.is_none() {
        let remaining = (1. - c.elapsed / LIMIT).clamp(0., 1.);
        draw_rectangle(
            -width / 2.,
            r.y - 11.,
            width * remaining,
            5.,
            if remaining < 0.3 { CORAL } else { ARCADE_GOLD },
        );
    }
    draw_texture_ex(
        game.textures.power_up(PowerUp::LightSwitch),
        r.x,
        r.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(r.size()),
            ..Default::default()
        },
    );
    for side in [Left, Right] {
        let face = panel.rocker(side);
        if c.answer == Some(side) {
            draw_rectangle(
                face.x,
                face.y,
                face.w,
                face.h,
                Color::new(0.1, 0.12, 0.22, 0.22),
            );
            draw_rectangle(face.x, face.y, face.w, face.h * 0.12, INK);
        }
        if c.result.is_some() && c.correct() == side {
            draw_rectangle_lines(face.x, face.y, face.w, face.h, 9., GREEN);
        } else if c.answer == Some(side) || (c.result.is_none() && highlighted == Some(side)) {
            draw_rectangle_lines(
                face.x,
                face.y,
                face.w,
                face.h,
                7.,
                if c.result.is_some() {
                    CORAL
                } else {
                    ARCADE_GOLD
                },
            );
        }
    }
    let skip_color = match c.result {
        Some(_) if c.correct() == Skip => GREEN,
        Some(_) if c.answer == Some(Skip) => CORAL,
        _ => PANEL,
    };
    let y = arcade::button_face(
        panel.skip,
        skip_color,
        BLACK,
        c.result.is_none() && highlighted == Some(Skip),
    );
    label(
        lang.pick("Auslassen", "Skip"),
        0.,
        y,
        21,
        if skip_color == PANEL { WHITE } else { INK },
    );
    let hint = if c.result.is_some() {
        lang.pick(
            "Links draußen  /  rechts drinnen",
            "Left outside  /  right inside",
        )
    } else if crate::touch_layout() {
        lang.pick("Schalter oder Auslassen antippen", "Tap a switch or Skip")
    } else {
        lang.pick(
            "Pfeiltasten  /  Leertaste oder Enter",
            "Arrow keys  /  Space or Enter",
        )
    };
    label(hint, 0., panel.skip.y + 60., 16, MUTED);
}

pub fn dim(game: &Game) {
    let Some((alpha, remark)) = game
        .world
        .active
        .blackout
        .and_then(|b| b.frame(game.world.timers.now))
    else {
        return;
    };
    set_default_camera();
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0., 0., 0., alpha),
    );
    if let Some(i) = remark {
        let v = viewport();
        set_camera(&arcade::camera(v));
        caption(
            insult(i, game.settings.language),
            -v.h * 0.16,
            v.w - 40.,
            CORAL,
        );
    }
    super::set_game_camera();
}

fn bulb(pos: Vec2, r: Vec2) {
    let bar = |x: f32, y: f32, w: f32, h: f32, color| {
        draw_rectangle(pos.x + x * r.x, pos.y + y * r.y, w * r.x, h * r.y, color)
    };
    for (size, alpha) in [(2.3, 0.10), (1.6, 0.24)] {
        draw_ellipse(
            pos.x,
            pos.y,
            size * r.x,
            size * r.y,
            0.,
            Color::new(1., 0.74, 0., alpha),
        );
    }
    bar(-0.65, -1.2, 1.3, 2.7, INK);
    bar(-1.1, -0.8, 2.2, 1.5, INK);
    bar(-0.55, -1., 1.1, 1.9, ARCADE_GOLD);
    bar(-0.9, -0.65, 1.8, 1.2, ARCADE_GOLD);
    bar(-0.58, -0.62, 0.53, 0.6, WHITE);
    bar(-0.44, 0.97, 0.88, 0.3, LIGHTGRAY);
}

pub fn bulbs(game: &Game, aspect: f32) {
    let e = &game.world.entities;
    let unit = vec2(1. / aspect.min(1.), aspect.max(1.));
    for ball in &e.bulbs {
        bulb(vec2(ball.x, ball.y), unit * ball.radius);
    }
    let p = e
        .player
        .active_hitbox(game.world.active.beer_fountain_end_time > 0.);
    for n in 0..e.bulb_charges {
        let dx = n as f32 - (e.bulb_charges as f32 - 1.) / 2.;
        bulb(
            vec2(p.x + p.width / 2. + dx * 14. * unit.x, p.y - 12. * unit.y),
            unit * 4.5,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_rockers_and_skip_are_separate_targets() {
        for (w, h) in [(320., 480.), (496., 288.), (810., 480.)] {
            let p = Panel::new(Rect::new(-w / 2., -h / 2., w, h));
            for side in [Left, Right] {
                assert_eq!(p.at(p.rocker(side).center()), Some(side));
            }
            assert_eq!(p.at(p.skip.center()), Some(Skip));
            assert_eq!(p.at(vec2(0., 0.)), None);
            assert!(p.skip.y + 67. <= h / 2.);
        }
    }
}
