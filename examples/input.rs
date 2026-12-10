//! `cargo run --example input`: the Input page's hero demo (examples/demos/input.rs) on the docs stage.
use freya::prelude::*;

#[path = "demos/grid.rs"]
mod grid;
#[path = "demos/input.rs"]
mod demo;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(652., 480.).with_background((18, 19, 21))))
}

fn app() -> impl IntoElement {
    rect().expanded().background((18, 19, 21)).padding(48.).center().child(demo::demo())
}
