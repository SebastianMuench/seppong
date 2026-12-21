use super::arcade::*;
use crate::menu::PauseAction;
use crate::settings::Language;
use macroquad::prelude::*;

pub fn set_ui_camera() {
    set_camera(&camera(viewport()));
}

pub fn pause_button() -> Rect {
    Rect::new(screen_width() - 48., 0., 48., 48.)
}
pub fn draw_pause_button() {
    let x = pause_button().x + 6.;
    button_face(Rect::new(x, 5., 36., 34.), ARCADE_GOLD, AMBER, false);
    for dx in [10., 21.] {
        draw_rectangle(x + dx, 14., 5., 16., INK);
    }
}

// Include five units of padding on each side.
pub(super) const HUD_WIDTH: i32 = 142;
pub(super) const HUD_HEIGHT: i32 = 30;

fn effects(
    lang: Language,
    h: &crate::power_ups::heroes::HeroEffects,
) -> [(&'static str, u8, &'static str); 4] {
    [
        (lang.pick("SOG", "PULL"), h.magnet.ceil() as u8, "s"),
        (lang.pick("DURCH", "PIERCE"), h.pierce, ""),
        ("GOLD", h.gold, ""),
        ("AUTO", h.auto.ceil() as u8, "s"),
    ]
}
pub fn hud(
    lang: Language,
    level: usize,
    remaining: usize,
    sauna: &crate::power_ups::sauna::Sauna,
    h: &crate::power_ups::heroes::HeroEffects,
) {
    let count = match lang {
        Language::German => format!("NOCH {remaining:02}"),
        Language::English => format!("{remaining:02} LEFT"),
    };
    let screen = vec2(screen_width(), screen_height());
    if crate::touch_layout() {
        set_default_camera();
        let wide = screen.x >= screen.y * 1.5;
        let width = if wide { 82. } else { 148. };
        draw_rectangle(3., 4., width, if wide { 52. } else { 29. }, INK);
        draw_rectangle(5., 6., 72., 24., ARCADE_GOLD);
        label(
            &format!("LV {level}/{}", crate::levels::LEVEL_COUNT),
            41.,
            18.,
            17,
            INK,
        );
        let (x, y) = if wide { (44., 43.) } else { (113., 18.) };
        label(&count, x, y, 16, WHITE);
        let mut i = 0;
        for (name, value, suffix) in effects(lang, h) {
            if value == 0 {
                continue;
            }
            let (x, y) = if wide {
                (3., 60. + i as f32 * 26.)
            } else {
                (3. + i as f32 * ((screen.x - 6.) / 4.).min(82.), 39.)
            };
            let w = if wide {
                82.
            } else {
                ((screen.x - 6.) / 4.).min(82.) - 2.
            };
            draw_rectangle(x, y, w, 24., INK);
            label(
                &format!("{name} {value}{suffix}"),
                x + w / 2.,
                y + 12.,
                15,
                ARCADE_GOLD,
            );
            i += 1;
        }
        if wide {
            super::sauna::bucket(sauna, 44., 74. + 26. * i as f32);
            super::forge::counter(h.forge.charges, 15., 108. + 26. * i as f32);
        } else {
            super::sauna::bucket(sauna, 174., 18.);
            super::forge::counter(h.forge.charges, 198., 18.);
        }
        return;
    }
    let extent = screen * (crate::WORLD_H / screen.x.min(screen.y));
    set_camera(&Camera2D {
        target: extent / 2.,
        zoom: vec2(2. / extent.x, 2. / extent.y),
        ..Default::default()
    });
    // When the board reaches the top, stack effects below the score.
    let beside = (extent.x - crate::WORLD_W) / 2. >= HUD_WIDTH as f32;
    let (mut x, mut y) = if beside { (5., 29.) } else { (142., 5.) };
    for (name, value, suffix) in effects(lang, h) {
        if value > 0 {
            draw_rectangle(x, y, 72., 20., INK);
            label(
                &format!("{name} {value}{suffix}"),
                x + 36.,
                y + 10.,
                14,
                ARCADE_GOLD,
            );
            if beside {
                y += 24.;
            } else {
                x += 74.;
            }
        }
    }
    super::sauna::bucket(sauna, x + 18., y + 10.);
    if beside {
        super::forge::counter(h.forge.charges, x, y + 42.);
    } else {
        super::forge::counter(h.forge.charges, x + 36., y + 10.);
    }
    let y = 5.;
    draw_rectangle(5., y, 132., 20., INK);
    draw_rectangle(6., y + 1., 60., 18., ARCADE_GOLD);
    label(
        &format!("LV {level} / {}", crate::levels::LEVEL_COUNT),
        36.,
        y + 10.,
        15,
        INK,
    );
    label(&count, 101., y + 10., 15, WHITE);
}

// An intact heart in the same palette as the broken heart on the result screen.
const LIFE_HEART: &[&str] = &[
    "  ####   ####  ",
    " #oooo# #oooo# ",
    "#o++ooo#oooooo#",
    "#o+ooooooooooox",
    "#ooooooooooooox",
    "xooooooooooooxx",
    " xooooooooooxx ",
    "  xooooooooxx  ",
    "   xooooooxx   ",
    "    xooooxx    ",
    "     xooxx     ",
    "      xxx      ",
];

pub fn extra_lives(count: u32) {
    if count == 0 {
        return;
    }
    set_default_camera();
    let text = format!("{count}x");
    let (font_size, aspect) = typography(22);
    let text_width = measure_text(&text, None, font_size, 1.).width * aspect;
    let x = 4.;
    let y = screen_height() - 39.;
    draw_rectangle(x, y, text_width + 42., 35., INK);
    label(&text, x + 5. + text_width / 2., y + 17.5, 22, WHITE);
    let pixel = 2.;
    let left = x + text_width + 10.;
    let top = y + 5.5;
    for (row, line) in LIFE_HEART.iter().enumerate() {
        for (col, value) in line.bytes().enumerate() {
            let color = match value {
                b'+' => WHITE,
                b'#' => color_u8!(255, 161, 152, 255),
                b'o' => CORAL,
                b'x' => color_u8!(167, 41, 71, 255),
                _ => continue,
            };
            draw_rectangle(
                left + col as f32 * pixel,
                top + row as f32 * pixel,
                pixel,
                pixel,
                color,
            );
        }
    }
}

fn panel(level: usize, title: &str, height: f32) {
    let view = viewport();
    draw_rectangle(view.x, view.y, view.w, view.h, Color { a: 0.48, ..INK });
    let top = -height / 2.;
    let w = (view.w - 12.).min(366.);
    button_face(Rect::new(-w / 2., top, w, height), INK, BLACK, false);
    label(&format!("LEVEL {level}"), 0., top + 28., 23, MUTED);
    pixel_title(
        title,
        top + if layout() == Layout::Wide { 44. } else { 57. },
        if crate::touch_layout() { 4.5 } else { 5. },
    );
}

pub fn draw_level_cleared(level: usize, lang: Language) {
    if crate::touch_layout() {
        panel(level, lang.pick("GESCHAFFT", "LEVEL CLEAR"), 196.);
        let y = button_face(Rect::new(-135., 23., 270., 51.), ARCADE_GOLD, AMBER, false);
        label(lang.pick("Weiter", "Tap to continue"), 0., y, 23, INK);
        return;
    }
    panel(level, lang.pick("GESCHAFFT", "LEVEL CLEAR"), 178.);
    let y = button_face(Rect::new(-139., 32., 278., 36.), ARCADE_GOLD, AMBER, false);
    label(
        lang.pick("LEERTASTE ODER TIPPEN", "SPACE / TAP TO CONTINUE"),
        0.,
        y,
        21,
        INK,
    );
}

fn pause_rows() -> impl Iterator<Item = (PauseAction, Rect)> {
    PauseAction::ALL.into_iter().enumerate().map(|(i, action)| {
        (
            action,
            if layout() == Layout::Wide {
                Rect::new(-139., -52. + i as f32 * 60., 278., 48.)
            } else {
                Rect::new(-139., -46. + i as f32 * 62., 278., 49.)
            },
        )
    })
}

fn pause_choice(point: Vec2) -> Option<PauseAction> {
    pause_rows().find_map(|(action, rect)| rect.contains(point).then_some(action))
}

pub fn pause_at(point: Vec2) -> Option<PauseAction> {
    pause_choice(camera(viewport()).screen_to_world(point))
}

pub fn draw_pause(level: usize, selected: PauseAction, lang: Language) {
    panel(
        level,
        lang.pick("PAUSE", "PAUSED"),
        if layout() == Layout::Wide { 276. } else { 320. },
    );
    let hover = pause_at(mouse_position().into());
    for (action, rect) in pause_rows() {
        let (y, color) = menu_button(rect, selected == action, hover == Some(action));
        label(action.label(lang), 0., y, 27, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PauseAction::*;

    #[test]
    fn pause_navigation_wraps_in_button_order() {
        assert_eq!(Resume.offset(-1), Menu);
        assert_eq!(Menu.offset(1), Resume);
        assert_eq!(Resume.offset(1), Restart);
        assert_eq!(Menu.offset(-1), Restart);
    }

    #[test]
    fn pause_only_accepts_presses_on_buttons() {
        assert_eq!(pause_choice(vec2(0., -22.)), Some(Resume));
        assert_eq!(pause_choice(vec2(0., 40.)), Some(Restart));
        assert_eq!(pause_choice(vec2(0., 102.)), Some(Menu));
        assert_eq!(pause_choice(vec2(0., 10.)), None);
        assert_eq!(pause_choice(vec2(150., 40.)), None);
    }
}
