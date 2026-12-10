//! `cargo run --example toast`: the Toast page's docs demos (examples/demos/toast_*.rs) on the site's
//! dark page. `TOAST_DEMO=custom` or `types` shows the others (each toaster stands at the window's edge).
use freya::prelude::*;
use liquid_glass::*;

#[path = "demos/grid.rs"]
mod grid;
#[path = "demos/toast_basic.rs"]
mod toast_basic;
#[path = "demos/toast_custom.rs"]
mod toast_custom;
#[path = "demos/toast_types.rs"]
mod toast_types;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(1280., 800.).with_title("Liquid Glass \u{b7} Toast").with_background((11, 11, 13))))
}

fn app() -> impl IntoElement {
    let demo = match std::env::var("TOAST_DEMO").as_deref() {
        Ok("custom") => toast_custom::demo(),
        Ok("types") => toast_types::demo(),
        _ => toast_basic::demo(),
    };
    SweepLayer::new().child(rect().expanded().center().background((11, 11, 13)).color(Color::WHITE).child(rect().width(Size::px(576.)).corner_radius(16.).background((23, 23, 26)).child(demo)))
}
