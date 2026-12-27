use super::arcade::*;
use crate::settings::Language;
use crate::{assets::GameTextures, menu::MenuOption};
use macroquad::prelude::*;

// Leave space for the native Exit button in the same 416 x 480 safe area.
fn row(index: usize, layout: Layout) -> Rect {
    let count = MenuOption::ALL.len() as f32;
    if layout == Layout::Wide {
        return Rect::new(
            -22.,
            -(count * 56.) / 2. - 12. + index as f32 * 56.,
            252.,
            46.,
        );
    }
    if layout == Layout::Portrait {
        return Rect::new(
            -130.,
            -26. - (count - 3.) * 30. + index as f32 * 64.,
            260.,
            52.,
        );
    }
    let extra = (4 - MenuOption::ALL.len()) as f32;
    Rect::new(
        -144.,
        -38. + extra * 20. + index as f32 * (56. + extra * 9.),
        288.,
        46.,
    )
}

pub fn menu_at(point: Vec2) -> Option<MenuOption> {
    let point = camera(viewport()).screen_to_world(point);
    MenuOption::ALL
        .into_iter()
        .enumerate()
        .find_map(|(i, option)| row(i, layout()).contains(point).then_some(option))
}

fn rally(textures: &GameTextures, t: f32, y: f32) {
    // A cap crosses the paddle between bounces, with a small recoil at contact.
    let phase = (t * 1.25) % 2.;
    let x = 96. * ((phase - 1.).abs() - 0.5);
    let u = phase.fract();
    let rise = 4. * u * (1. - u);
    let recoil = 4. * (1. - rise * 3.).max(0.);
    super::bottle::draw_paddle(
        &textures.paddle,
        Rect::new(x * 0.6 - 69., y + recoil, 138., 49.),
        WHITE,
    );
    draw_texture_ex(
        &textures.ball,
        x - 12.,
        y - 16. - 37. * rise + recoil,
        WHITE,
        DrawTextureParams {
            dest_size: Some(Vec2::splat(24.)),
            rotation: t * 4.,
            ..Default::default()
        },
    );
}

fn icon(option: MenuOption) -> [u8; 7] {
    match option {
        MenuOption::Play => [16, 24, 30, 31, 30, 24, 16],
        MenuOption::Settings => [4, 21, 14, 27, 14, 21, 4],
        MenuOption::ItemOverview => [27, 27, 27, 0, 27, 27, 27],
        #[cfg(not(target_arch = "wasm32"))]
        MenuOption::Exit => [28, 16, 18, 23, 18, 16, 28],
    }
}

pub fn draw_menu(selected: MenuOption, textures: &GameTextures, lang: Language) {
    let t = get_time() as f32;
    let view = viewport();
    match layout() {
        Layout::Desktop => backdrop(true, t),
        Layout::Portrait => draw_backdrop(true, t, |x, y| x.abs() < 140. && y.abs() < 222.),
        Layout::Wide => draw_backdrop(true, t, |x, y| {
            y > view.h / 2. - 36. || (x.abs() < 240. && y.abs() < 115.)
        }),
    }
    let start = row(0, layout()).y;
    if layout() == Layout::Wide {
        let mut cam = camera(view);
        cam.target.x = 140.;
        set_camera(&cam);
        pixel_title("SEP PONG", -99., 4.);
        rally(textures, t, 10.);
        set_camera(&camera(view));
    } else {
        pixel_title(
            "SEP PONG",
            start - 180.,
            if crate::touch_layout() { 6.5 } else { 8. },
        );
        rally(textures, t, start - 56.);
    }
    let hovered = menu_at(mouse_position().into());
    for (i, option) in MenuOption::ALL.into_iter().enumerate() {
        let rect = row(i, layout());
        let (mid, text) = menu_button(rect, selected == option, hovered == Some(option));
        pixels(&icon(option), rect.x + 18., mid - 10.5, 3., text);
        label(
            option.label(lang),
            rect.center().x + if crate::touch_layout() { 10. } else { 0. },
            mid,
            25,
            text,
        );
    }
    let bottom = row(MenuOption::ALL.len() - 1, layout()).bottom();
    if crate::touch_layout() {
        if layout() == Layout::Wide {
            label(
                lang.pick(
                    "Zum Steuern ziehen. Für Klebebälle loslassen.",
                    "Drag to move. Lift to release sticky balls.",
                ),
                0.,
                viewport().h / 2. - 17.,
                17,
                WHITE,
            );
        } else {
            label(
                lang.pick("Zum Steuern ziehen.", "Drag to move the paddle."),
                0.,
                (bottom + 31.).min(209.),
                18,
                WHITE,
            );
            label(
                lang.pick(
                    "Finger heben löst Klebebälle.",
                    "Lift to release sticky balls.",
                ),
                0.,
                (bottom + 54.).min(230.),
                16,
                MUTED,
            );
        }
        return;
    }
    label(
        lang.pick(
            "Antippen oder Pfeiltasten und Enter",
            "Tap or use arrows and Enter",
        ),
        0.,
        bottom + 25.,
        17,
        WHITE,
    );
    label(
        lang.pick(
            "Zum Steuern ziehen. Finger heben löst Klebebälle.",
            "Drag to move, lift to release sticky balls",
        ),
        0.,
        bottom + 45.,
        15,
        color_u8!(172, 186, 219, 255),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_fits_between_title_and_hints() {
        assert!(row(0, Layout::Desktop).y - 180. >= -240.);
        for i in 1..MenuOption::ALL.len() {
            assert!(row(i - 1, Layout::Desktop).bottom() + 5. < row(i, Layout::Desktop).y);
        }
        assert!(row(MenuOption::ALL.len() - 1, Layout::Desktop).bottom() + 55. <= 240.);
    }
}
