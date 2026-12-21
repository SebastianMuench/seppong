use super::arcade::*;
use crate::{
    game::Game,
    minigames::pirates::{Challenge, Input, Phase},
};
use macroquad::prelude::*;

#[derive(Clone)]
pub struct Art {
    plank: Texture2D,
    crew: [Texture2D; 2],
}

impl Art {
    pub async fn load() -> (Self, Image) {
        let sheet = load_image("assets/verraeter-an-bord.png").await.unwrap();
        let sprite = |x, y, w, h| {
            let texture = Texture2D::from_image(&sheet.sub_image(Rect::new(x, y, w, h)));
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        (
            Self {
                plank: sprite(736., 66., 395., 533.),
                crew: [
                    sprite(48., 650., 540., 582.),
                    sprite(638., 672., 596., 561.),
                ],
            },
            sheet.sub_image(Rect::new(94., 50., 488., 565.)),
        )
    }
}

fn portrait(i: usize) -> Rect {
    if crate::touch_layout() {
        let w = ((viewport().w - 25.) / 2.).min(if layout() == Layout::Wide { 158. } else { 184. });
        let h = w * 1.08 + 42.;
        let gap = if layout() == Layout::Wide { 49. } else { 5. };
        return Rect::new(
            if i == 0 { -w - gap } else { gap },
            -h / 2. + if layout() == Layout::Wide { 5. } else { 29. },
            w,
            h,
        );
    }
    Rect::new(if i == 0 { -199. } else { 61. }, -75., 138., 185.)
}

pub fn input(press: Option<Vec2>) -> Input {
    if let Some(p) = press {
        let point = camera(viewport()).screen_to_world(p);
        if let Some(i) = (0..2).find(|&i| portrait(i).contains(point)) {
            return Input::Pick(i);
        }
    }
    if is_key_pressed(KeyCode::Left) {
        Input::Focus(0)
    } else if is_key_pressed(KeyCode::Right) {
        Input::Focus(1)
    } else if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
        Input::Confirm
    } else {
        Input::None
    }
}

fn deck(t: f32) {
    let v = viewport();
    set_camera(&camera(v));
    clear_background(color_u8!(13, 21, 50, 255));
    for i in 0..110 {
        let x = v.x + (i * 137) as f32 % v.w;
        let y = v.y + (i * 79) as f32 % (-v.y);
        draw_rectangle(
            x,
            y,
            2.,
            2.,
            Color::new(1., 0.9, 0.7, 0.55 + 0.35 * (t + i as f32).sin()),
        );
    }
    for j in 0..10 {
        let y = -48. + j as f32 * 12.;
        draw_rectangle(
            v.x,
            y,
            v.w,
            12.,
            color_u8!(17, 83 - j * 5, 126 - j * 6, 255),
        );
        for i in 0..(v.w / 70.) as i32 {
            let x = v.x + i as f32 * 70. + (j * 31 % 53) as f32 + 6. * (t + j as f32).sin();
            draw_rectangle(x, y, 18., 2., color_u8!(58, 135, 166, 255));
        }
    }
    let wood = color_u8!(91, 46, 46, 255);
    let rim = color_u8!(191, 107, 63, 255);
    for i in -((v.w / 92.) as i32)..=(v.w / 92.) as i32 {
        draw_rectangle(i as f32 * 46. - 9., 32., 18., 60., wood);
    }
    draw_rectangle(v.x, 25., v.w, 13., wood);
    draw_rectangle(v.x, 25., v.w, 3., rim);
    draw_rectangle(v.x, 84., v.w, v.h, INK);
    for i in 0..(v.h / 26.) as i32 {
        let y = 85. + 26. * i as f32;
        draw_rectangle(v.x, y, v.w, 23., wood);
        draw_rectangle(v.x, y, v.w, 2., rim);
        for j in 0..=(v.w / 140.) as i32 {
            let x = v.x + 140. * j as f32 + (i * 67 % 140) as f32;
            draw_rectangle(x, y, 3., 24., INK);
            draw_rectangle(x + 8., y + 10., 4., 4., INK);
            draw_rectangle(x + 26., y + 14., 62., 2., color_u8!(120, 60, 48, 255));
        }
    }
}

fn sprite(tex: &Texture2D, center: Vec2, width: f32) {
    let size = tex.size() * (width / tex.width());
    let p = center - size / 2.;
    draw_texture_ex(
        tex,
        p.x,
        p.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        },
    );
}

pub fn draw(game: &Game, c: Challenge) {
    if let Phase::Kraken { row } = c.phase {
        game.draw_playing();
        super::set_game_camera();
        let brick = game.world.entities.grid.block_rect(0, row);
        tentacle(c.reach(), brick.y + brick.height * 0.5, c.elapsed);
        return;
    }
    let lang = game.settings.language;
    let art = &game.textures.pirates;
    deck(c.elapsed);
    let reveal = matches!(c.phase, Phase::Reveal);
    let title = if !reveal {
        lang.pick("Wähle den Meuterer!", "Pick the mutineer!")
    } else if c.won() {
        lang.pick("Meuterer entlarvt!", "Mutineer exposed!")
    } else {
        lang.pick("Ein treues Crewmitglied!", "A loyal crew member!")
    };
    let wide = layout() == Layout::Wide;
    let mobile = crate::touch_layout();
    if !wide {
        label(
            lang.pick("VERRÄTER AN BORD!", "TRAITOR ON BOARD!"),
            0.,
            if mobile { -227. } else { -186. },
            20,
            CORAL,
        );
    }
    label(
        title,
        0.,
        if wide {
            -120.
        } else if mobile {
            -199.
        } else {
            -140.
        },
        if mobile { 25 } else { 34 },
        ARCADE_GOLD,
    );
    for (i, crew) in art.crew.iter().enumerate() {
        let rect = portrait(i);
        let x = rect.center().x;
        let chosen = c.selected == i;
        let edge = if chosen {
            ARCADE_GOLD
        } else {
            color_u8!(93, 101, 142, 255)
        };
        button_face(rect, edge, INK, false);
        draw_rectangle(rect.x + 4., rect.y + 4., rect.w - 8., rect.h - 43., INK);
        sprite(crew, vec2(x, rect.center().y - 17.), rect.w - 10.);
        let name = if reveal {
            if i == c.mutineer {
                lang.pick("Meuterer", "Mutineer")
            } else {
                "Crew"
            }
        } else if i == 0 {
            lang.pick("Links", "Left")
        } else {
            lang.pick("Rechts", "Right")
        };
        label(
            name,
            x,
            rect.bottom() - 20.,
            23,
            if chosen { INK } else { WHITE },
        );
    }
    let slide = if reveal {
        (c.elapsed / 0.32).min(1.)
    } else {
        0.
    };
    let start = if mobile && !wide {
        vec2(0., -139.)
    } else {
        vec2(0., 6.)
    };
    let chosen = portrait(c.selected);
    // Land on the outer shoulder so the face and role stay visible.
    let target = if mobile {
        let x = if c.selected == 0 {
            chosen.x + 36.
        } else {
            chosen.right() - 36.
        };
        vec2(x, chosen.bottom() - 83.)
    } else {
        vec2(chosen.center().x, 36.)
    };
    let pos = start.lerp(target, slide);
    let (width, landed) = match layout() {
        Layout::Portrait => (65., 65.),
        Layout::Wide => (92., 65.),
        Layout::Desktop => (82., 47.),
    };
    sprite(&art.plank, pos, width + (landed - width) * slide);
    let y = if wide {
        133.
    } else if mobile {
        197.
    } else {
        168.
    };
    let w = (viewport().w - 16.).min(366.);
    let h = if wide { 21. } else { 46. };
    button_face(Rect::new(-w / 2., y - h / 2., w, h), INK, BLACK, false);
    let hint = if !reveal {
        if mobile {
            lang.pick("Figur antippen", "Tap a character")
        } else {
            lang.pick(
                "Antippen oder  <  >  und Enter",
                "Tap or use  <  >  and Enter",
            )
        }
    } else if c.won() {
        lang.pick("Der Kraken greift an!", "The Kraken attacks!")
    } else {
        lang.pick("Zurück an Bord!", "Back on board!")
    };
    label(hint, 0., y, if wide { 16 } else { 21 }, WHITE);
}

fn tentacle(reach: f32, y: f32, t: f32) {
    // Layer bands along a travelling wave, with suckers moving with the tip.
    for layer in 0..5 {
        for i in 0..(reach / 3.).ceil() as i32 {
            let d = i as f32 * 3.;
            let x = reach - d - 3.;
            let r = 3. + 16. * (d / 280.).min(1.);
            let mid = y + 5. * (d * 0.044 + t * 11.).sin();
            let (top, h, color) = match layer {
                0 => (-r - 3., r * 2. + 6., INK),
                1 => (-r, r * 2., color_u8!(91, 34, 152, 255)),
                2 => (-r, r * 1.1, color_u8!(161, 74, 216, 255)),
                3 => (-r + 1., 3., color_u8!(225, 147, 255, 255)),
                _ => (r * 0.42, r * 0.58, color_u8!(240, 109, 169, 255)),
            };
            draw_rectangle(x, (mid + top).round(), 4., h.ceil(), color);
            if layer == 4 && i % 6 == 0 && i > 4 {
                draw_rectangle(x, mid + r - 3., 9., 7., color_u8!(255, 192, 186, 255));
                draw_rectangle(x + 2., mid + r - 1., 5., 3., color_u8!(104, 38, 103, 255));
            }
        }
    }
}
