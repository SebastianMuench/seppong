use super::arcade::*;
use crate::{
    assets::GameTextures,
    entities::PowerUp,
    menu::GalleryState,
    power_ups::{ItemInfo, POWER_UP_CATALOG},
    settings::{GameSettings, GameSpeed, Language, SettingOption, SettingsMenuState},
};
use macroquad::prelude::*;

fn setting_row(view: Rect, layout: Layout, index: usize) -> Rect {
    let w = if layout == Layout::Desktop {
        328.
    } else {
        (view.w - 20.).min(408.)
    };
    if layout == Layout::Wide {
        let w = ((view.w - 32.) / 2.).min(300.);
        let x = if index.is_multiple_of(2) { -w - 6. } else { 6. };
        return Rect::new(x, -94. + (index / 2) as f32 * 58., w, 50.);
    }
    Rect::new(-w / 2., -151. + index as f32 * 51., w, 45.)
}

fn selector(row: Rect, previous: bool) -> Rect {
    Rect::new(
        row.right() - if previous { 154. } else { 46. },
        row.y,
        44.,
        row.h,
    )
}

fn half_height(view: Rect, layout: Layout) -> f32 {
    view.h.min(if layout == Layout::Portrait {
        720.
    } else {
        600.
    }) / 2.
}

fn back_button(view: Rect, layout: Layout) -> Rect {
    if layout != Layout::Desktop {
        return Rect::new(-65., half_height(view, layout) - 55., 130., 44.);
    }
    Rect::new(-77., view.h.min(600.) * 0.5 - 58., 154., 42.)
}

fn card(view: Rect, layout: Layout, index: usize) -> Rect {
    let (margin, top, reserved) = match layout {
        Layout::Desktop => (36., 63., 202.),
        Layout::Portrait => (18., 47., 178.),
        Layout::Wide => (20., 35., 137.),
    };
    let width = (view.w - margin).min(528.);
    let half = half_height(view, layout);
    let step_x = (width + 10.) / layout.columns() as f32;
    let index = index % layout.page_size();
    let step_y = (half * 2. - reserved) / layout.rows() as f32;
    Rect::new(
        -width / 2. + (index % layout.columns()) as f32 * step_x,
        -half + top + (index / layout.columns()) as f32 * step_y,
        step_x - 10.,
        step_y - 9.,
    )
}

#[derive(Clone, Copy)]
pub enum SettingAction {
    Previous,
    Next,
    Speed(GameSpeed),
    Volume(u8),
}

fn speed_slot(row: Rect, speed: GameSpeed) -> Rect {
    Rect::new(
        row.right() - 154. + speed as usize as f32 * 50.,
        row.y,
        50.,
        row.h,
    )
}

fn draw_speed(row: Rect, mid: f32, selected: GameSpeed, icons: &[Texture2D; 3]) {
    for speed in GameSpeed::ALL {
        let slot = speed_slot(row, speed);
        let x = slot.center().x;
        let active = speed == selected;
        draw_rectangle(slot.x, mid - 21., slot.w, 42., INK);
        if active {
            draw_rectangle(slot.x + 1., mid - 20., 48., 40., SKYBLUE);
            draw_rectangle(
                slot.x + 3.,
                mid - 18.,
                44.,
                36.,
                color_u8!(37, 73, 102, 255),
            );
        }
        let icon = &icons[speed as usize];
        let size = icon.size() * (34. / icon.height()).min(44. / icon.width());
        draw_texture_ex(
            icon,
            x - size.x / 2.,
            mid - size.y / 2.,
            if active {
                WHITE
            } else {
                Color::new(0.75, 0.75, 0.8, 1.)
            },
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    }
}

fn volume_at(row: Rect, x: f32) -> u8 {
    (((x - (row.right() - 144.)) / 130.).clamp(0., 1.) * 10.).round() as u8
}

pub fn settings_input(
    menu: &mut SettingsMenuState,
    press: Option<Vec2>,
) -> Option<(SettingOption, SettingAction)> {
    if let Some(p) = press {
        let tapped = setting_at(p);
        menu.dragging = tapped
            .and_then(|(opt, action)| matches!(action, SettingAction::Volume(_)).then_some(opt));
        return tapped;
    }
    if !is_mouse_button_down(MouseButton::Left) {
        menu.dragging = None;
    }
    let option = menu.dragging?;
    let row = setting_row(viewport(), layout(), option as usize);
    let point = camera(viewport()).screen_to_world(mouse_position().into());
    Some((option, SettingAction::Volume(volume_at(row, point.x))))
}

fn setting_at(point: Vec2) -> Option<(SettingOption, SettingAction)> {
    let point = camera(viewport()).screen_to_world(point);
    SettingOption::ALL
        .into_iter()
        .enumerate()
        .find_map(|(i, option)| {
            let row = setting_row(viewport(), layout(), i);
            if !row.contains(point) {
                return None;
            }
            let action = if matches!(option, SettingOption::Music | SettingOption::Effects) {
                if point.x < row.right() - 154. {
                    return None;
                }
                SettingAction::Volume(volume_at(row, point.x))
            } else if option == SettingOption::Speed {
                GameSpeed::ALL
                    .into_iter()
                    .find(|&speed| speed_slot(row, speed).contains(point))
                    .map_or(SettingAction::Next, SettingAction::Speed)
            } else if (crate::touch_layout() && selector(row, true).contains(point))
                || (!crate::touch_layout() && (40. ..65.).contains(&point.x))
            {
                SettingAction::Previous
            } else {
                SettingAction::Next
            };
            Some((option, action))
        })
}

fn page_button(view: Rect, layout: Layout, delta: isize) -> Rect {
    if layout != Layout::Desktop {
        return Rect::new(
            115. * delta as f32 - 33.,
            back_button(view, layout).y,
            66.,
            44.,
        );
    }
    Rect::new(
        141. * delta as f32 - 36.,
        back_button(view, layout).y,
        72.,
        42.,
    )
}

pub fn page_at(point: Vec2) -> Option<isize> {
    let view = viewport();
    let point = camera(view).screen_to_world(point);
    [-1, 1]
        .into_iter()
        .find(|&delta| page_button(view, layout(), delta).contains(point))
}

pub fn item_at(gallery: &GalleryState, point: Vec2) -> Option<usize> {
    let view = viewport();
    let point = camera(view).screen_to_world(point);
    gallery
        .visible()
        .find(|&i| card(view, gallery.layout, i).contains(point))
}

pub fn back_at(point: Vec2) -> bool {
    let view = viewport();
    back_button(view, layout()).contains(camera(view).screen_to_world(point))
}

fn draw_back(lang: Language) {
    let rect = back_button(viewport(), layout());
    let mid = button_face(rect, PANEL, BLACK, back_at(mouse_position().into()));
    pixels(&[0, 4, 8, 31, 8, 4, 0], rect.x + 13., mid - 10.5, 3., WHITE);
    if crate::touch_layout() {
        label(lang.pick("Zurück", "Back"), 9., mid, 21, WHITE);
        return;
    }
    label(lang.pick("Zurück", "Back"), -15., mid, 22, WHITE);
    draw_rectangle(19., mid - 11., 47., 22., INK);
    label("ESC", 42., mid, 16, MUTED);
}

pub fn draw_settings(menu: &SettingsMenuState, settings: &GameSettings, icons: &[Texture2D; 3]) {
    let lang = settings.language;
    let t = get_time() as f32;
    backdrop(true, t);
    if layout() == Layout::Wide {
        pixel_title(lang.pick("OPTIONEN", "SETTINGS"), -142., 3.);
    } else {
        pixel_title(
            lang.pick("OPTIONEN", "SETTINGS"),
            -219.,
            if crate::touch_layout() { 5.5 } else { 6. },
        );
    }
    let hover = setting_at(mouse_position().into()).map(|(option, _)| option);
    for (i, option) in SettingOption::ALL.into_iter().enumerate() {
        let rect = setting_row(viewport(), layout(), i);
        if option == SettingOption::Fullscreen && settings.fullscreen.is_none() {
            let mid = button_face(rect, PANEL, BLACK, false);
            label(option.label(lang), rect.x + rect.w * 0.21, mid, 17, MUTED);
            label(
                settings.value_label(option),
                rect.x + rect.w * 0.72,
                mid,
                16,
                MUTED,
            );
            continue;
        }
        let (mid, text) = menu_button(
            rect,
            option == menu.selected_option(),
            hover == Some(option),
        );
        if matches!(option, SettingOption::Music | SettingOption::Effects) {
            let volume = if option == SettingOption::Music {
                settings.music_volume
            } else {
                settings.effects_volume
            };
            let start = rect.right() - 144.;
            let thumb = start + 13. * f32::from(volume);
            label(
                option.label(lang),
                (rect.x + start - 10.) / 2.,
                mid,
                if rect.w < 265. { 17 } else { 20 },
                text,
            );
            draw_rectangle(start - 10., mid - 19., 150., 38., INK);
            draw_rectangle(start, mid - 3., 130., 6., PANEL);
            draw_rectangle(start, mid - 3., thumb - start, 6., SKYBLUE);
            draw_rectangle(
                thumb - 7.,
                mid - 12.,
                14.,
                24.,
                if volume == 0 { CORAL } else { ARCADE_GOLD },
            );
            draw_rectangle(thumb - 2., mid - 7., 4., 14., INK);
            continue;
        }
        if option == SettingOption::Speed {
            if crate::touch_layout() {
                label(
                    option.label(lang),
                    (rect.x + selector(rect, true).x) / 2.,
                    mid,
                    if rect.w < 265. { 15 } else { 20 },
                    text,
                );
            } else {
                draw_text(option.label(lang), rect.x + 14., mid + 7., 22., text);
            }
            draw_speed(rect, mid, settings.speed, icons);
            continue;
        }
        if crate::touch_layout() {
            let prev = selector(rect, true);
            let next = selector(rect, false);
            let title = if option == SettingOption::ItemFrequency {
                lang.pick("Item-Rate", "Item rate")
            } else {
                option.label(lang)
            };
            label(
                title,
                (rect.x + prev.x) / 2.,
                mid,
                if rect.w < 265. { 15 } else { 20 },
                text,
            );
            draw_rectangle(prev.x, mid - 22., next.right() - prev.x, 44., INK);
            label(
                settings.value_label(option),
                prev.right() + 32.,
                mid,
                16,
                WHITE,
            );
            label("<", prev.center().x, mid, 24, ARCADE_GOLD);
            label(">", next.center().x, mid, 24, ARCADE_GOLD);
            continue;
        }
        draw_text(option.label(lang), rect.x + 14., mid + 7., 22., text);
        draw_rectangle(40., mid - 15., 110., 30., INK);
        label(settings.value_label(option), 95., mid, 17, WHITE);
        label("<", 51., mid, 16, CORAL);
        label(">", 139., mid, 16, CORAL);
    }
    match layout() {
        Layout::Portrait => label(
            lang.pick("Tippen oder Regler ziehen", "Tap or drag a slider"),
            0.,
            166.,
            17,
            WHITE,
        ),
        Layout::Wide => {}
        Layout::Desktop => label(
            lang.pick(
                "Zeile antippen oder Links/Rechts",
                "Tap a row or use Left and Right",
            ),
            0.,
            166.,
            17,
            MUTED,
        ),
    }
    draw_back(lang);
}

pub fn draw_item_overview(
    gallery: &GalleryState,
    textures: &GameTextures,
    settings: &GameSettings,
) {
    let lang = settings.language;
    let enabled = &settings.enabled_items;
    let view = viewport();
    let half = half_height(view, gallery.layout);
    let t = get_time() as f32;
    #[cfg(feature = "preview")]
    let t = gallery.preview_time.unwrap_or(t);
    backdrop(true, t);
    if gallery.layout != Layout::Wide {
        pixel_title(
            lang.pick("ALLE ITEMS", "ITEM OVERVIEW"),
            -half + 8.,
            match gallery.layout {
                Layout::Wide | Layout::Portrait => 4.,
                Layout::Desktop => 4.5,
            },
        );
    }
    // Populate the font atlas before any cards are submitted to WebGL.
    let font_size = if crate::touch_layout() {
        16
    } else if card(view, gallery.layout, 0).w >= 150. {
        17
    } else {
        15
    };
    for item in &POWER_UP_CATALOG[gallery.visible()] {
        measure_text(item.name(lang), None, typography(font_size).0, 1.);
        measure_text(item.tier.label(), None, typography(16).0, 1.);
    }
    let hover = item_at(gallery, mouse_position().into());
    for i in gallery.visible() {
        let item = &POWER_UP_CATALOG[i];
        let rect = card(view, gallery.layout, i);
        let selected = i == gallery.selected_index();
        let active = enabled.contains(&item.power_up);
        let (face, shadow, text) = if selected {
            (ARCADE_GOLD, AMBER, INK)
        } else if active {
            (PANEL, BLACK, WHITE)
        } else {
            (color_u8!(34, 38, 61, 255), BLACK, MUTED)
        };
        let mid = button_face(rect, face, shadow, hover == Some(i));
        let (center, size) = if crate::touch_layout() {
            (
                vec2(rect.center().x - 7., mid - 9.),
                (rect.h - 23.).min(88.),
            )
        } else {
            (vec2(rect.center().x, mid - 8.), (rect.h - 20.).min(55.))
        };
        super::pickups::draw(
            textures,
            item.power_up,
            center,
            size,
            t,
            super::pickups::Display::Gallery {
                lit: active || selected,
            },
        );
        let status = vec2(rect.right() - 19., mid - rect.h / 2. + 12.);
        let badge = vec2(rect.x + 14., status.y + 2.);
        draw_rectangle(badge.x - 10., badge.y - 10., 20., 20., INK);
        draw_rectangle(badge.x - 8., badge.y - 8., 16., 16., item.tier.color());
        label(item.tier.label(), badge.x, badge.y, 16, INK);
        draw_rectangle(status.x - 15., status.y - 8., 30., 16., INK);
        let (state, color) = if active {
            (lang.pick("AN", "ON"), color_u8!(104, 235, 173, 255))
        } else {
            (lang.pick("AUS", "OFF"), CORAL)
        };
        label(
            state,
            status.x,
            status.y,
            if crate::touch_layout() { 14 } else { 13 },
            color,
        );
        label(
            item.name(lang),
            rect.center().x,
            mid + rect.h / 2. - 11.,
            font_size,
            text,
        );
    }
    if crate::touch_layout() {
        let item = gallery.selected_item();
        let text = if item.power_up == PowerUp::StickyPaddle {
            lang.pick(
                "Bälle kleben fest. Finger heben zum Lösen.",
                "Catches balls on the paddle. Lift to release.",
            )
        } else {
            item.description(lang)
        };
        let wide = gallery.layout == Layout::Wide;
        wrapped(
            text,
            0.,
            half - if wide { 91. } else { 114. },
            view.w - 18.,
            16,
            WHITE,
        );
        let hint = format!(
            "{}   |   {} / {}",
            lang.pick("Zum Umschalten antippen", "Tap to toggle"),
            gallery.page() + 1,
            gallery.layout.page_count()
        );
        if wide {
            label(&hint, 0., -half + 19., 16, MUTED);
        } else {
            label(&hint, 0., half - 74., 16, MUTED);
        }
    } else {
        description(gallery.selected_item(), lang, half - 132.);
        label(
            &format!(
                "{}    |    {} {} / {}",
                lang.pick("Antippen oder Leertaste", "Tap or Space to toggle"),
                lang.pick("Seite", "Page"),
                gallery.page() + 1,
                gallery.layout.page_count()
            ),
            0.,
            half - 79.,
            16,
            MUTED,
        );
    }
    let hover = page_at(mouse_position().into());
    for (delta, text, enabled) in [
        (-1, "<", gallery.page() > 0),
        (1, ">", gallery.page() + 1 < gallery.layout.page_count()),
    ] {
        let rect = page_button(view, layout(), delta);
        let mid = button_face(
            rect,
            if enabled { ARCADE_GOLD } else { PANEL },
            BLACK,
            enabled && hover == Some(delta),
        );
        label(
            text,
            rect.center().x,
            mid,
            28,
            if enabled { INK } else { MUTED },
        );
    }
    draw_back(lang);
}

fn description(item: &ItemInfo, lang: Language, y: f32) {
    let text = item.description(lang);
    if measure_text(text, None, 17, 1.).width <= 366. {
        label(text, 0., y + 9., 17, WHITE);
    } else {
        let split = text
            .match_indices(' ')
            .map(|(i, _)| i)
            .min_by_key(|i| i.abs_diff(text.len() / 2))
            .unwrap_or(text.len());
        label(&text[..split], 0., y, 17, WHITE);
        label(text[split..].trim_start(), 0., y + 19., 17, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_fit_above_back_button() {
        for (layout, w, h) in [
            (Layout::Desktop, 416., 480.),
            (Layout::Portrait, 320., 480.),
            (Layout::Wide, 496., 288.),
        ] {
            let view = Rect::new(-w / 2., -h / 2., w, h);
            let mut bottom = view.y;
            for i in 0..SettingOption::ALL.len() {
                let row = setting_row(view, layout, i);
                if layout == Layout::Wide && i % 2 == 1 {
                    assert!(!row.overlaps(&setting_row(view, layout, i - 1)));
                } else {
                    assert!(row.y > bottom && row.h >= 44.);
                }
                bottom = row.bottom() + 5.; // button shadow
            }
            assert!(bottom < back_button(view, layout).y);
        }
    }

    #[test]
    fn volume_targets_clamp_drags_and_round_to_steps() {
        let row = Rect::new(-150., 0., 300., 45.);
        assert_eq!(volume_at(row, -100.), 0);
        assert_eq!(volume_at(row, 71.), 5);
        assert_eq!(volume_at(row, 260.), 10);
    }

    #[test]
    fn speed_icons_have_separate_touch_targets() {
        for row in [
            Rect::new(-150., 0., 300., 52.),
            Rect::new(-204., 0., 408., 44.),
        ] {
            for speed in GameSpeed::ALL {
                let slot = speed_slot(row, speed);
                assert!(slot.w >= 44. && slot.h >= 44.);
                assert!(slot.x >= row.x && slot.right() <= row.right());
                for other in GameSpeed::ALL {
                    assert_eq!(
                        speed_slot(row, other).contains(slot.center()),
                        speed == other
                    );
                }
            }
        }
    }

    #[test]
    fn touch_selectors_have_distinct_targets() {
        let row = Rect::new(-150., -28., 300., 56.);
        let prev = selector(row, true);
        let next = selector(row, false);
        assert!(!prev.overlaps(&next));
        for r in [prev, next] {
            assert!(r.w >= 44. && r.h >= 44. && row.contains(r.center()));
        }
    }
    #[test]
    fn cards_and_back_button_have_separate_hit_targets() {
        for (layout, w, h) in [
            (Layout::Desktop, 416., 480.),
            (Layout::Portrait, 320., 480.),
            (Layout::Wide, 496., 288.),
        ] {
            let view = Rect::new(-w / 2., -h / 2., w, h);
            let mut buttons = vec![
                back_button(view, layout),
                page_button(view, layout, -1),
                page_button(view, layout, 1),
            ];
            buttons.extend((0..layout.page_size()).map(|i| card(view, layout, i)));
            for (i, r) in buttons.iter().enumerate() {
                assert!(view.contains(r.point()) && view.contains(vec2(r.right(), r.bottom())));
                assert!(buttons[..i].iter().all(|other| !r.overlaps(other)));
                if layout != Layout::Desktop {
                    assert!(r.w >= 44. && r.h >= 44.);
                }
            }
        }
    }
}
