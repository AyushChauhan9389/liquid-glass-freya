//! glass-accordion-basic.tsx: press a pill and it grows into a card with its text while the others
//! make room. The arrows step from card to card without closing one; the cross, or Escape, hands
//! the card back to its pill. Behind them, the fine grid (15 × 13 cells), centred on the list.

use freya::prelude::*;
use liquid_glass::*;

/// The docs' stage: `relative isolate flex h-… w-full max-w-xl items-center justify-center`, with
/// the fine grid behind (40 px cells, each drawing its own top and left line, `bg-white/10`),
/// centred, `dy` px below the middle.
fn stage(height: f32, cols: usize, rows: usize, dy: f32, demo: impl IntoElement) -> Rect {
    let grid = super::grid::grid(cols, rows);
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(height))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().offset_y(dy).child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().layer(8).child(demo))
}

pub fn demo() -> Element {
    // `flex h-[34rem] max-w-xl items-center gap-4 px-4`.
    stage(
        544.,
        15,
        13,
        0.,
        GlassAccordion::new([
            ("Shahada", "The testimony that there is no god but Allah, and that Muhammad is His messenger."),
            ("Salah", "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba."),
            ("Zakat", "One fortieth of the savings held for a year, given to those in need."),
            ("Sawm", "The fast of Ramadan: no food or drink from dawn until sunset, for a month."),
            ("Hajj", "The pilgrimage to Mecca, once in a lifetime for those who are able to make it."),
        ])
        .width(576.)
        .height(544.),
    )
    .into()
}
