//! `cargo run --example action`: the Action Button's docs demo alone.
use freya::prelude::*;
use liquid_glass::*;

fn main() {
    launch(LaunchConfig::new().with_window(WindowConfig::new(app).with_size(600., 400.).with_background((23, 23, 26))))
}

fn app() -> impl IntoElement {
    let mut round = use_state(|| 0u32);
    SweepLayer::new().child(rect()
        .expanded()
        .center()
        .spacing(24.)
        .background((23, 23, 26))
        .color(Color::WHITE)
        .child(
            GlassActionButton::new("Deploy to production", || async {
                freya_core::io::timer::timer(std::time::Duration::from_millis(1400)).await;
                Ok(())
            })
            .reset_key(round() as u64)
            .size(ActionSize::Lg)
            .tinted((10, 108, 255))
            .color(Color::WHITE)
            .pending_label("Deploying")
            .success_label("Deployed")
            .sweep(ActionSweep {
                // The wave in blue: deep, vivid, light and pale.
                from: Some(SweepFrom::Center),
                colors: Some([
                    Color::from_rgb(11, 63, 184),
                    Color::from_rgb(10, 108, 255),
                    Color::from_rgb(90, 169, 255),
                    Color::from_rgb(214, 233, 255),
                ]),
                ..ActionSweep::new()
            }),
        )
        .child(rect().color((150, 150, 160)).on_press(move |_| *round.write() += 1).child("↻ Start over")))
}
