//! The docs' fine grid behind clear glass (the Press demo's): 40 px cells, each drawing its own top
//! and left line in `bg-white/10`, fainter the further it is from the middle.
//!
//! Painted by one element. As a rect a cell with an `opacity` of its own, it was some 270 nodes and
//! 90 layers a grid, on every frame (Freya repaints the whole window each frame).

use freya::prelude::*;
use freya_core::style::render_callback::{RenderContext as FillContext, RenderTarget};
use skia_safe as sk;

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

pub fn grid(cols: usize, rows: usize) -> Rect {
    let painter = RenderCallback::new(move |ctx: &mut FillContext| {
        let RenderTarget::Background { canvas, .. } = &mut ctx.target else { return };
        let mut paint = sk::Paint::default();
        for i in 0..cols * rows {
            let (col, row) = (i % cols, i / cols);
            let alpha = (26. * fade(col, row, cols, rows)).round() as u8;
            if alpha == 0 {
                continue;
            }
            paint.set_color(sk::Color::from_argb(alpha, 255, 255, 255));
            let (x, y) = (col as f32 * 40., row as f32 * 40.);
            canvas.draw_rect(sk::Rect::from_xywh(x, y, 40., 1.), &paint);
            // (Below the top line: the corner is drawn once, as one cell under one opacity is.)
            canvas.draw_rect(sk::Rect::from_xywh(x, y + 1., 1., 39.), &paint);
        }
    });
    rect().width(Size::px(cols as f32 * 40.)).height(Size::px(rows as f32 * 40.)).background(painter)
}
