//! glass-select-basic.tsx: open it and the list swells out of the whole button, a neck stretches
//! between them and snaps, and the options arrive one by one. Close it and the same motion plays
//! backwards. Behind it, only a fine grid on the page's own colour, centred on the button (which
//! sits 14 px below the middle, under its label).

use freya::prelude::*;
use liquid_glass::*;

const OPTIONS: [&str; 4] = ["Standard", "Express", "Same day", "Pickup (closed today)"];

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
        let mut value = use_state(|| None::<usize>);
        stage(
            384.,
            13,
            7,
            14.,
            GlassSelect::new("Choose a speed", OPTIONS, move |i| value.set(Some(i))).label("Delivery").disabled(3).selected(value()),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
