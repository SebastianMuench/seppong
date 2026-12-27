use crate::entities::{PADDLE_TEXTURE_H, PADDLE_TEXTURE_W};
use macroquad::prelude::*;

// Offsets on the original canvas. The faint top row starts one pixel above the hitbox.
const LEFT: f32 = 84.;
const TOP: f32 = 111.;

pub(super) fn draw_paddle(texture: &Texture2D, mut rect: Rect, tint: Color) {
    if !crate::touch_layout() {
        let sx = rect.w / PADDLE_TEXTURE_W;
        let sy = rect.h / PADDLE_TEXTURE_H;
        rect = Rect::new(
            rect.x + LEFT * sx,
            rect.y + TOP * sy,
            texture.width() * sx,
            texture.height() * sy,
        );
    }
    draw_texture_ex(
        texture,
        rect.x,
        rect.y,
        tint,
        DrawTextureParams {
            dest_size: Some(rect.size()),
            ..Default::default()
        },
    );
}

pub(super) fn upright(texture: &Texture2D, rect: Rect) -> (Rect, f32) {
    if crate::touch_layout() {
        return (rect, 14.);
    }
    // Rotating counterclockwise turns the old right padding into the top padding.
    let top = PADDLE_TEXTURE_W - LEFT - texture.height();
    let sx = rect.w / PADDLE_TEXTURE_H;
    let sy = rect.h / PADDLE_TEXTURE_W;
    let dest = Rect::new(
        rect.x + TOP * sx,
        rect.y + top * sy,
        texture.width() * sx,
        texture.height() * sy,
    );
    (dest, 132. - top)
}
