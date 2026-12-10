//! glass-menu-basic.tsx: press the three dots and the round button's own glass pours down into the
//! menu and the dots go. Press outside, pick an item or press Escape and it runs the same way back.

use freya::prelude::*;
use liquid_glass::*;

// shortcut: hugeicons' own paths are not in this repo; these are drawn to the same 24 px grid and 1.5 px stroke.
const ELLIPSIS: &[&str] = &["M5 12h.01M12 12h.01M19 12h.01"];
const HEART: &[&str] = &["M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7Z"];
const SHARE: &[&str] = &["M12 3v12", "m7.5 7.5 4.5-4.5 4.5 4.5", "M5 13v5a3 3 0 0 0 3 3h8a3 3 0 0 0 3-3v-5"];
const DOWNLOAD: &[&str] = &["M12 3v12", "m7 10 5 5 5-5", "M5 21h14"];
const FOLDER_INPUT: &[&str] = &["M2 9V5a2 2 0 0 1 2-2h4l2 3h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-1", "M2 13h10", "m9 10 3 3-3 3"];
const DELETE: &[&str] = &["M3 6h18", "M8.5 6V4.5A1.5 1.5 0 0 1 10 3h4a1.5 1.5 0 0 1 1.5 1.5V6", "m5.5 6 1 13.5A1.5 1.5 0 0 0 8 21h8a1.5 1.5 0 0 0 1.5-1.5l1-13.5", "M10 11v5M14 11v5"];

fn icon(paths: &'static [&'static str]) -> Element {
    StrokeIcon::new(paths, 16., 1.5).into()
}

/// The docs' stage: `relative isolate flex h-… w-full max-w-xl items-center justify-center`, with
/// the fine grid behind (40 px cells, each drawing its own top and left line, `bg-white/10`),
/// centred, `dy` px below the middle.
pub fn stage(height: f32, cols: usize, rows: usize, dy: f32, demo: impl IntoElement) -> Rect {
    let grid = super::grid::grid(cols, rows);
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(height))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().offset_y(dy).child(grid))
        // (The grid is nested deeper than the glass: Freya paints by depth, so the demo is lifted over it.)
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().layer(8).child(demo))
}

pub fn demo() -> Element {
    stage(
        416.,
        13,
        9,
        0.,
        GlassMenu::new("More")
            .icon(StrokeIcon::new(ELLIPSIS, 16., 2.5))
            .item(GlassMenuItem::new("Save to library").icon(icon(HEART)))
            .item(GlassMenuItem::new("Share").icon(icon(SHARE)))
            .item(GlassMenuItem::new("Download").icon(icon(DOWNLOAD)))
            .item(GlassMenuItem::new("Move to").icon(icon(FOLDER_INPUT)).sub([
                GlassMenuItem::new("Favourites"),
                GlassMenuItem::new("Archive"),
                GlassMenuItem::new("New folder…"),
            ]))
            .separator()
            // `text-red-400` on dark glass.
            .item(GlassMenuItem::new("Delete").icon(StrokeIcon::new(DELETE, 16., 1.5).color((255, 100, 103))).destructive()),
    )
    .into()
}
