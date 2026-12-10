//! glass-action-button-basic.tsx: press it and the arrow droplet melts into the button and stays
//! merged. "Start over" changes `reset_key`: the droplet splits off again and the label morphs back.
//! `sweep`: the page leans in towards the button while the deploy runs, and on the success the wave
//! opens as a ring from the button, its colours turned blue.

use std::time::Duration;

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

use super::icons;

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut run = use_state(|| 0u64);
        // `flex flex-col items-center gap-6`
        rect()
            .center()
            .spacing(24.)
            .child(
                GlassActionButton::new("Deploy to production", || async {
                    timer(Duration::from_millis(1400)).await;
                    Ok(())
                })
                .reset_key(run())
                .size(ActionSize::Lg)
                .tinted((10, 108, 255))
                .color(Color::WHITE)
                .pending_label("Deploying")
                .success_label("Deployed")
                .sweep(ActionSweep {
                    from: Some(SweepFrom::Center),
                    // BLUE: deep, vivid, light and pale.
                    colors: Some([Color::from_rgb(11, 63, 184), Color::from_rgb(10, 108, 255), Color::from_rgb(90, 169, 255), Color::from_rgb(214, 233, 255)]),
                    ..ActionSweep::new()
                }),
            )
            // `flex items-center gap-1.5 text-sm dark:text-neutral-400`, the icon `size-3.5`.
            .child(
                rect()
                    .horizontal()
                    .cross_align(Alignment::center())
                    .spacing(6.)
                    .font_size(14.)
                    .color((163, 163, 163))
                    .cursor(CursorIcon::Pointer)
                    .on_press(move |_| *run.write() += 1)
                    .child(Element::from(StrokeIcon::new(icons::ROTATE_CCW, 14., 1.5).color((163, 163, 163))))
                    .child("Start over"),
            )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
