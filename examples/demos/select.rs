//! glass-select-basic.tsx: open it and the list swells out of the whole button, a neck stretches
//! between them and snaps, and the options arrive one by one. Close it and the same motion plays
//! backwards. Behind it, only a fine grid on the page's own colour, centred on the button (which
//! sits 14 px below the middle, under its label).

use freya::prelude::*;
use liquid_glass::*;

const OPTIONS: [&str; 4] = ["Standard", "Express", "Same day", "Pickup (closed today)"];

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
