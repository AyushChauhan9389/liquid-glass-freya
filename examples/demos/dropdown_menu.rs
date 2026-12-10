//! glass-dropdown-menu-basic.tsx: open it and the button itself unfolds into the menu, which
//! settles around it. Close it and the menu folds back into the button.

use freya::prelude::*;
use liquid_glass::*;

// shortcut: hugeicons' own paths are not in this repo; these are drawn to the same 24 px grid and 1.5 px stroke.
const CHEVRON_DOWN: &[&str] = &["m6 9 6 6 6-6"];
const PENCIL: &[&str] = &["M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z", "m15 5 3 3"];
const COPY: &[&str] = &["M11.5 9h7a2.5 2.5 0 0 1 2.5 2.5v7a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 9 18.5v-7A2.5 2.5 0 0 1 11.5 9Z", "M15 9V5.5A2.5 2.5 0 0 0 12.5 3h-7A2.5 2.5 0 0 0 3 5.5v7A2.5 2.5 0 0 0 5.5 15H9"];
const SHARE: &[&str] = &["M12 3v12", "m7.5 7.5 4.5-4.5 4.5 4.5", "M5 13v5a3 3 0 0 0 3 3h8a3 3 0 0 0 3-3v-5"];
const DELETE: &[&str] = &["M3 6h18", "M8.5 6V4.5A1.5 1.5 0 0 1 10 3h4a1.5 1.5 0 0 1 1.5 1.5V6", "m5.5 6 1 13.5A1.5 1.5 0 0 0 8 21h8a1.5 1.5 0 0 0 1.5-1.5l1-13.5", "M10 11v5M14 11v5"];

fn icon(paths: &'static [&'static str]) -> Element {
    StrokeIcon::new(paths, 16., 1.5).into()
}

/// 1 around the middle of the grid, falling to 0 at its edge.
fn fade(col: usize, row: usize, cols: usize, rows: usize) -> f32 {
    let (c, r) = (cols as f32, rows as f32);
    let d = ((col as f32 - (c - 1.) / 2.) / (c / 2.)).hypot((row as f32 - (r - 1.) / 2.) / (r / 2.));
    ((1. - d) / 0.45).clamp(0., 1.)
}

/// The docs' stage: `relative isolate flex h-… w-full max-w-xl items-center justify-center`, with
/// the fine grid behind (40 px cells, each drawing its own top and left line, `bg-white/10`),
/// centred, `dy` px below the middle.
fn stage(height: f32, cols: usize, rows: usize, dy: f32, demo: impl IntoElement) -> Rect {
    let cells = (0..cols * rows).map(|i| {
        let (col, row) = (i % cols, i / cols);
        let line = |w: f32, h: f32| rect().position(Position::new_absolute()).width(Size::px(w)).height(Size::px(h)).background((255, 255, 255, 26));
        rect()
            .position(Position::new_absolute().left(col as f32 * 40.).top(row as f32 * 40.))
            .width(Size::px(40.))
            .height(Size::px(40.))
            .opacity(fade(col, row, cols, rows))
            .child(line(40., 1.))
            .child(line(1., 40.))
            .into()
    });
    let grid = rect().width(Size::px(cols as f32 * 40.)).height(Size::px(rows as f32 * 40.)).children(cells.collect::<Vec<Element>>());
    rect()
        .width(Size::fill())
        .max_width(Size::px(576.))
        .height(Size::px(height))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().offset_y(dy).child(grid))
        .child(rect().position(Position::new_absolute()).width(Size::fill()).height(Size::fill()).center().child(demo))
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        stage(
            384.,
            13,
            7,
            0.,
            GlassDropdownMenu::new("Options")
                .over(GlassDropdownOver::Center)
                .trailing(rect().opacity(0.6).child(icon(CHEVRON_DOWN)))
                .item(GlassMenuItem::new("Rename").icon(icon(PENCIL)))
                .item(GlassMenuItem::new("Duplicate").icon(icon(COPY)))
                .item(GlassMenuItem::new("Share").icon(icon(SHARE)))
                .separator()
                // `text-red-400` on dark glass.
                .item(GlassMenuItem::new("Delete").icon(StrokeIcon::new(DELETE, 16., 1.5).color((255, 100, 103))).destructive()),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
