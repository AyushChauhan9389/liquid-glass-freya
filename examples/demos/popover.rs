//! glass-popover-basic.tsx: press it and the button lets go of its label and unfolds, right where
//! it is, into the popover: round all the way, a little past it, then settled. Pick a time and it
//! folds back into the button.

use freya::prelude::*;
use liquid_glass::*;

// shortcut: hugeicons' own paths are not in this repo; these are drawn to the same 24 px grid and 1.5 px stroke.
const ALARM: &[&str] = &["M20 13a8 8 0 1 1-16 0a8 8 0 1 1 16 0Z", "M12 9v4l2 2", "M5 3 2 6", "m22 6-3-3"];
const MOON: &[&str] = &["M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z"];
const SUNRISE: &[&str] = &["M17 18a5 5 0 0 0-10 0", "M12 2v7", "m4.2 10.2 1.4 1.4M2 18h2M20 18h2M18.4 11.6l1.4-1.4M22 22H2", "m8 6 4-4 4 4"];
const TIMES: [(&str, &[&str]); 3] = [("In an hour", ALARM), ("Tonight at 8", MOON), ("Tomorrow morning", SUNRISE)];

fn icon(paths: &'static [&'static str]) -> Element {
    StrokeIcon::new(paths, 16., 1.5).into()
}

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
        let mut picked = use_state(|| None::<usize>);
        let mut popover = GlassPopover::new(picked().map_or("Remind me", |i| TIMES[i].0))
            .leading(icon(ALARM))
            .title("Remind me")
            .description("We will send one notification, then leave you alone.");
        for (i, (label, paths)) in TIMES.into_iter().enumerate() {
            popover = popover.close(GlassPopoverClose::new(label).icon(icon(paths)).on_press(move |()| picked.set(Some(i))));
        }
        stage(480., 13, 7, 0., popover)
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
